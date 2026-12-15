#!/bin/sh

export HOME=/root
test_arch=$(/musl/busybox uname -m)

prepare_libc() {
	prepared_libc="$1"
	libc_busybox="$prepared_libc/busybox"

	if [ ! -x "$libc_busybox" ]; then
		echo "Missing test BusyBox: $libc_busybox"
		return 1
	fi

	"$libc_busybox" --install -s "$prepared_libc"
	if [ "$prepared_libc" = /musl ]; then
		case "$test_arch" in
			riscv64) musl_loaders='ld-musl-riscv64.so.1 ld-musl-riscv64-sf.so.1' ;;
			loongarch64) musl_loaders='ld-musl-loongarch-lp64d.so.1 ld-musl-loongarch64.so.1' ;;
			*) musl_loaders= ;;
		esac
		for musl_loader in $musl_loaders; do
			if [ ! -e "$prepared_libc/lib/$musl_loader" ]; then
				"$libc_busybox" ln -s libc.so "$prepared_libc/lib/$musl_loader"
			fi
		done
	fi
}

activate_libc() {
	activated_libc="$1"
	libc_busybox="$activated_libc/busybox"
	if [ ! -f /etc/passwd ]; then
		printf '%s\n' \
			'root:x:0:0:root:/root:/bin/sh' \
			'nobody:x:65534:65534:nobody:/nonexistent:/bin/false' \
			> /etc/passwd
	fi
	if [ ! -f /etc/group ]; then
		printf '%s\n' \
			'root:x:0:' \
			'nobody:x:65534:' \
			> /etc/group
	fi
	"$libc_busybox" ln -sf "$libc_busybox" /bin/busybox
	if [ "$test_arch" = loongarch64 ]; then
		# LA BusyBox defaults to Hush, which hides caller locals used by LTP.
		# Use its Ash applet for both PATH lookups and /bin/sh shebangs.
		printf '#!/bin/busybox ash\nexec /bin/busybox ash "$@"\n' > /bin/.test-sh
		"$libc_busybox" chmod +x /bin/.test-sh
		"$libc_busybox" ln -sf /bin/.test-sh /bin/sh
		"$libc_busybox" ln -sf /bin/.test-sh "$activated_libc/sh"
	else
		"$libc_busybox" ln -sf "$libc_busybox" /bin/sh
	fi
	"$libc_busybox" ln -sf "$libc_busybox" /busybox
	"$libc_busybox" ln -sf "$libc_busybox" /usr/bin/env
	"$libc_busybox" ln -sfn "$activated_libc/lib" /lib
	# LA binaries use /lib64 for PT_INTERP; glibc searches /usr/lib64.
	# Point both at /lib so a libc switch updates both paths.
	if [ "$test_arch" = loongarch64 ]; then
		for lib_dir in /lib64 /usr/lib64; do
			if [ ! -e "$lib_dir" ] && [ ! -L "$lib_dir" ]; then
				"$libc_busybox" ln -s /lib "$lib_dir"
			fi
		done
	fi
	if [ -x "$activated_libc/lmbench_all" ]; then
		compat_dirs_ready=1
		for compat_dir in /code /code/lmbench_src /code/lmbench_src/bin /code/lmbench_src/bin/build; do
			if [ ! -d "$compat_dir" ] && ! "$libc_busybox" mkdir "$compat_dir"; then
				compat_dirs_ready=0
				break
			fi
		done
		if [ "$compat_dirs_ready" -eq 1 ]; then
			"$libc_busybox" ln -sf "$activated_libc/lmbench_all" /code/lmbench_src/bin/build/lmbench_all
		fi
	fi
	printf '#!/bin/sh\nexec /bin/sh "$@"\n' > /bin/bash
	"$libc_busybox" chmod +x /bin/bash
	PATH="$activated_libc/ltp/testcases/bin:$activated_libc:/bin:/usr/bin"
	export PATH
}

# Local shell use bypasses the default competition test scheduler.
if [ "${RUN_MODE:-test}" = shell ]; then
	prepare_libc /musl
	activate_libc /musl
	cd /root 2>/dev/null || cd /
	PS1='starry:~# '
	export PS1
	echo "Interactive BusyBox shell. Type 'exit' to leave the shell."
	/musl/busybox sh -i
	echo "Shell exited; the guest kernel is idle. Press Ctrl-A X to close QEMU."
	exit 0
fi

if [ -n "$TEST_ONLY" ]; then
	if [ "$TEST_ONLY" = unix_abstract_bind ]; then
		unix_fixture_mount=/root/unix_abstract_bind
		/musl/busybox mkdir "$unix_fixture_mount"
		if ! /musl/busybox mount -t vfat /dev/vda1 "$unix_fixture_mount"; then
			echo "Failed to mount the temporary abstract socket regression disk"
			exit 1
		fi
		status=0
		for libc_dir in /musl /glibc; do
			prepare_libc "$libc_dir"
			activate_libc "$libc_dir"
			libc_name=${libc_dir#/}
			echo "#### Running abstract socket regression for $libc_dir ####"
			test_binary=/root/unix_abstract_bind_$libc_name
			if ! /musl/busybox cp \
				"$unix_fixture_mount/unix_abstract_bind_$libc_name" "$test_binary"; then
				status=1
				continue
			fi
			if /musl/busybox chmod +x "$test_binary"; then
				"$test_binary" || status=1
			else
				status=1
			fi
			/musl/busybox rm "$test_binary"
		done
		if [ -f "$unix_fixture_mount/force_guest_failure" ]; then
			echo "INTENTIONAL guest regression failure requested"
			status=1
		fi
		if ! /musl/busybox umount "$unix_fixture_mount"; then
			echo "Failed to unmount the temporary abstract socket regression disk"
			status=1
		fi
		/musl/busybox rmdir "$unix_fixture_mount"
		echo "#### UNIX_ABSTRACT_BIND_GUEST_STATUS=$status ####"
		exit "$status"
	fi

	if [ "$TEST_ONLY" = hackbench ]; then
		status=0
		for libc_dir in /musl /glibc; do
			prepare_libc "$libc_dir"
			activate_libc "$libc_dir"
			cd "$libc_dir" || continue
			echo "#### Running filtered hackbench $libc_dir ####"
			./hackbench -l 1 || status=$?
		done
		exit "$status"
	fi
	case "$TEST_ONLY" in
		ltp-batch:*)
			ltp_batch=${TEST_ONLY#ltp-batch:}
			ltp_libc=${ltp_batch%%:*}
			ltp_cases=${ltp_batch#*:}
			case "$ltp_libc" in
				musl|glibc) libc_dir="/$ltp_libc" ;;
				*)
					echo "Use TEST_ONLY=ltp-batch:<musl|glibc>:<case>,<case>"
					exit 2
					;;
			esac
			case "$ltp_cases" in
				''|,*|*,|*,,*|*/*)
					echo "Invalid LTP batch: $TEST_ONLY"
					exit 2
					;;
			esac
			prepare_libc "$libc_dir"
			activate_libc "$libc_dir"
			cd "$libc_dir" || exit 1
			echo "#### OS COMP TEST GROUP START ltp-$ltp_libc ####"
			found_case=0
			status=0
			saved_ifs=$IFS
			IFS=,
			for ltp_case in $ltp_cases; do
				IFS=$saved_ifs
				ltp_binary="ltp/testcases/bin/$ltp_case"
				if [ ! -f "$ltp_binary" ]; then
					echo "No LTP case named $ltp_case under $libc_dir"
					status=2
					IFS=,
					continue
				fi
				found_case=1
				echo "RUN LTP CASE $ltp_case"
				"$ltp_binary"
				case_status=$?
				echo "END LTP CASE $ltp_case : $case_status"
				if [ "$case_status" -ne 0 ]; then status=$case_status; fi
				IFS=,
			done
			IFS=$saved_ifs
			echo "#### OS COMP TEST GROUP END ltp-$ltp_libc ####"
			if [ "$found_case" -eq 0 ]; then exit 2; fi
			exit "$status"
			;;
		ltp:*)
			ltp_case=${TEST_ONLY#ltp:}
			ltp_libcs='/musl /glibc'
			case "$ltp_case" in
				musl:*) ltp_libcs=/musl; ltp_case=${ltp_case#musl:} ;;
				glibc:*) ltp_libcs=/glibc; ltp_case=${ltp_case#glibc:} ;;
			esac
			case "$ltp_case" in
				''|*/*)
					echo "Use TEST_ONLY=ltp:<case-basename>"
					exit 2
					;;
			esac
			found_case=0
			status=0
			for libc_dir in $ltp_libcs; do
				ltp_binary="$libc_dir/ltp/testcases/bin/$ltp_case"
				[ -f "$ltp_binary" ] || continue
				found_case=1
				prepare_libc "$libc_dir"
				activate_libc "$libc_dir"
				cd "$libc_dir" || continue
				echo "#### Running filtered LTP case $libc_dir/$ltp_case ####"
				echo "RUN LTP CASE $ltp_case"
				"ltp/testcases/bin/$ltp_case"
				case_status=$?
				echo "END LTP CASE $ltp_case : $case_status"
				if [ "$case_status" -ne 0 ]; then
					echo "#### $libc_dir/$ltp_case exited with status $case_status ####"
					status=$case_status
				fi
			done
			if [ "$found_case" -eq 0 ]; then
				echo "No LTP case named $ltp_case found under /musl or /glibc"
				exit 2
			fi
			exit "$status"
			;;
	esac

	found_test=0
	status=0
	test_libcs='/musl /glibc'
	case "$TEST_ONLY" in
		musl:*)
			TEST_ONLY=${TEST_ONLY#musl:}
			test_libcs=/musl
			;;
		glibc:*)
			TEST_ONLY=${TEST_ONLY#glibc:}
			test_libcs=/glibc
			;;
	esac
	for libc_dir in $test_libcs; do
		prepare_libc "$libc_dir"
		[ -f "$libc_dir/$TEST_ONLY" ] || continue
		found_test=1
		runtime_libc="$libc_dir"
		[ "$TEST_ONLY" = basic_testcode.sh ] && runtime_libc=/glibc
		activate_libc "$runtime_libc"
		cd "$libc_dir" || continue
		echo "#### Running filtered test $libc_dir/$TEST_ONLY ####"
		sh "$TEST_ONLY"
		test_status=$?
		if [ "$test_status" -ne 0 ]; then
			echo "#### $libc_dir/$TEST_ONLY exited with status $test_status ####"
			status=$test_status
		fi
	done
	if [ "$found_test" -eq 0 ]; then
		echo "No test script named $TEST_ONLY found under $test_libcs"
		exit 2
	fi
	exit "$status"
fi

run_bounded_ltp() {
	# Hush can lose an earlier background job's status when another job is
	# waited. Run only the LTP scheduler under the configured Ash shell.
	ltp_runner_dir="/tmp/ltp-runner-script-$$"
	if ! /musl/busybox mkdir "$ltp_runner_dir"; then
		echo "LTP runner: cannot create scheduler state; stopping"
		return 1
	fi
	/musl/busybox cat > "$ltp_runner_dir/watcher" <<'LTP_WATCHER'
ltp_timer=
ltp_work=$2
ltp_cancel_requested=0
ltp_cancel_sent=0
ltp_cancel_timer() {
	ltp_cancel_requested=1
	if [ -n "$ltp_timer" ] && [ -f "$ltp_work/timer-ready" ] &&
		kill -USR2 "$ltp_timer" 2>/dev/null; then
		ltp_cancel_sent=1
	fi
}
trap 'ltp_cancel_timer' USR1
ltp_claim_marker() {
	set -C
	2>/dev/null > "$1"
	ltp_claim_status=$?
	set +C
	return "$ltp_claim_status"
}
ltp_stop_case_group() {
	kill -TERM -"$2" 2>/dev/null || :
	"$1" sleep .2 || :
	kill -KILL -"$2" 2>/dev/null || :
}
if ! : > "$2/watcher-ready"; then
	echo "LTP runner: reason=watcher_ready_write watcher=$$"
	: > "$2/watch-error"
	ltp_stop_case_group "$1" "$3"
	exit 1
fi
"$1" sh -c '
	ltp_timer_work=$1
	ltp_timer_sleep=
	ltp_cancel_requested=0
	ltp_cancel_timer() {
		ltp_cancel_requested=1
		if [ -n "$ltp_timer_sleep" ]; then
			kill -USR2 "$ltp_timer_sleep" 2>/dev/null || :
			wait "$ltp_timer_sleep" 2>/dev/null
			ltp_cancel_status=$?
			if [ "$ltp_cancel_status" -eq 140 ]; then
				: > "$ltp_timer_work/timer-cancelled"
				exit 42
			fi
			echo "LTP runner: reason=sleep_cancel_wait timer=$$ sleep=$ltp_timer_sleep wait=$ltp_cancel_status"
			exit "$ltp_cancel_status"
		fi
	}
	trap "ltp_cancel_timer" USR2
	: > "$1/timer-ready" || exit 1
	"$2" sleep 30 &
	ltp_timer_sleep=$!
	if [ "$ltp_cancel_requested" -ne 0 ]; then
		ltp_cancel_timer
	fi
	wait "$ltp_timer_sleep"
	exit $?
' timer "$2" "$1" &
ltp_timer=$!
timer=$ltp_timer
[ -n "$timer" ] || exit 1
case "$timer" in
	*[!0-9]*|0|1)
		: > "$2/watch-error"
		ltp_stop_case_group "$1" "$3"
		exit 1
		;;
esac
ltp_count=0
while [ ! -f "$2/timer-ready" ]; do
	ltp_count=$((ltp_count + 1))
	if [ "$ltp_count" -ge 30 ] || ! "$1" sleep .1; then
		echo "LTP runner: reason=timer_ready_wait timer=$timer polls=$ltp_count"
		: > "$2/watch-error"
		kill -KILL "$timer" 2>/dev/null || :
		ltp_stop_case_group "$1" "$3"
		exit 1
	fi
done
if ! : > "$2/timer-$timer"; then
	echo "LTP runner: reason=timer_pid_write timer=$timer"
	kill -KILL "$timer" 2>/dev/null || :
	: > "$2/watch-error"
	ltp_stop_case_group "$1" "$3"
	exit 1
fi
if [ "$ltp_cancel_requested" -ne 0 ] &&
	[ "$ltp_cancel_sent" -eq 0 ]; then
	ltp_cancel_timer
fi
wait "$timer"
timer_status=$?
ltp_first_wait=$timer_status
if [ "$ltp_cancel_requested" -ne 0 ] &&
	[ "$timer_status" -eq 138 ]; then
	# ash may return from wait when USR1 runs the trap; reap the timer
	# wrapper again to observe its acknowledged cancellation.
	wait "$timer"
	timer_status=$?
fi
if [ "$timer_status" -eq 42 ] &&
	[ "$ltp_cancel_requested" -ne 0 ] &&
	[ "$ltp_cancel_sent" -ne 0 ] &&
	[ -f "$2/timer-cancelled" ] &&
	[ -f "$2/completed" ] && [ ! -f "$2/deadline" ]; then
	:
elif [ "$timer_status" -eq 0 ]; then
	:
else
	echo "LTP runner: reason=timer_wait watcher=$$ timer=$timer first=$ltp_first_wait final=$timer_status cancel_requested=$ltp_cancel_requested cancel_sent=$ltp_cancel_sent"
	: > "$2/watch-error"
	ltp_stop_case_group "$1" "$3"
	exit 1
fi
if ! : > "$2/timerstatus-$timer_status"; then
	echo "LTP runner: reason=timer_status_write timer=$timer status=$timer_status"
	: > "$2/watch-error"
	ltp_stop_case_group "$1" "$3"
	exit 1
fi
if [ "$timer_status" -eq 0 ]; then
	if ltp_claim_marker "$2/decision"; then
		ltp_status_found=0
		for ltp_status_file in "$2"/status-*; do
			[ ! -f "$ltp_status_file" ] ||
				ltp_status_found=1
		done
		if [ "$ltp_status_found" -ne 0 ] ||
			! kill -0 "$3" 2>/dev/null; then
			: > "$2/deadline-raced"
		fi
		: > "$2/deadline"
		ltp_stop_case_group "$1" "$3"
	fi
fi
exit 0
LTP_WATCHER
	if [ "$?" -ne 0 ]; then
		/musl/busybox rm -rf "$ltp_runner_dir"
		echo "LTP runner: cannot write watchdog; stopping"
		return 1
	fi
	/musl/busybox cat > "$ltp_runner_dir/runner" <<'LTP_RUNNER'
ltp_claim_marker() {
	set -C
	2>/dev/null > "$1"
	ltp_claim_status=$?
	set +C
	return "$ltp_claim_status"
}

ltp_reap_supervisor() {
	ltp_reap_pid=$1
	ltp_reap_count=0
	while kill -0 "$ltp_reap_pid" 2>/dev/null; do
		ltp_reap_count=$((ltp_reap_count + 1))
		if [ "$ltp_reap_count" -ge 30 ] ||
			! "$ltp_bb" sleep .1; then
			echo "LTP runner: supervisor did not exit; terminating"
			kill -TERM "$ltp_reap_pid" 2>/dev/null || :
			"$ltp_bb" sleep .2 || :
			kill -KILL "$ltp_reap_pid" 2>/dev/null || :
			ltp_reap_count=0
			while kill -0 "$ltp_reap_pid" 2>/dev/null; do
				ltp_reap_count=$((ltp_reap_count + 1))
				if [ "$ltp_reap_count" -ge 30 ] ||
					! "$ltp_bb" sleep .1; then
					echo "LTP runner: supervisor exit unconfirmed"
					return 1
				fi
			done
			wait "$ltp_reap_pid" 2>/dev/null || :
			return 1
		fi
	done
	wait "$ltp_reap_pid" 2>/dev/null
}

ltp_unconfirmed() {
	ltp_reasons="${ltp_reasons:+$ltp_reasons,}$1"
}

run_bounded_ltp_case() {
	ltp_file=$1
	ltp_name=${ltp_file##*/}
	ltp_sequence=$((ltp_sequence + 1))
	ltp_work="/tmp/ltp-runner-$$-$ltp_sequence"
	ltp_reasons=
	ltp_event=unknown
	ltp_timer_status=unknown
	if ! "$ltp_bb" mkdir "$ltp_work"; then
		echo "LTP runner: cannot create case state for $ltp_name"
		return 1
	fi

	echo "RUN LTP CASE $ltp_name"
	(
		"$ltp_bb" setsid "$ltp_file" &
		ltp_child=$!
		if ! : > "$ltp_work/pid-$ltp_child"; then
			kill -TERM -"$ltp_child" 2>/dev/null || :
			"$ltp_bb" sleep .2 || :
			kill -KILL -"$ltp_child" 2>/dev/null || :
			wait "$ltp_child" 2>/dev/null || :
			exit 1
		fi
		wait "$ltp_child"
		ltp_result=$?
		: > "$ltp_work/status-$ltp_result" || exit 1
		if ltp_claim_marker "$ltp_work/decision"; then
			: > "$ltp_work/completed" || exit 1
			ltp_count=0
			while :; do
				set -- "$ltp_work"/watchdog-*
				[ -f "$1" ] && break
				ltp_count=$((ltp_count + 1))
				[ "$ltp_count" -lt 30 ] || exit 1
				"$ltp_bb" sleep .1 || exit 1
			done
			ltp_watchdog=${1##*/watchdog-}
			case "$ltp_watchdog" in
				''|*[!0-9]*|0|1) exit 1 ;;
			esac
			kill -USR1 "$ltp_watchdog" || exit 1
		else
			exit 0
		fi
	) &
	ltp_supervisor=$!

	ltp_child=
	ltp_count=0
	# The PID marker is authoritative. A completed status without it must
	# never be parsed as a process-group ID.
	while [ -z "$ltp_child" ]; do
		set -- "$ltp_work"/pid-*
		[ ! -f "$1" ] || ltp_child=${1##*/pid-}
		[ -z "$ltp_child" ] || break
		if ! kill -0 "$ltp_supervisor" 2>/dev/null; then
			echo "LTP runner: supervisor exited before recording the process group for $ltp_name"
			ltp_reap_supervisor "$ltp_supervisor" || :
			return 1
		fi
		ltp_count=$((ltp_count + 1))
		if [ "$ltp_count" -ge 30 ] || ! "$ltp_bb" sleep .1; then
			echo "LTP runner: $ltp_name has no confirmed process group; stopping"
			kill -TERM "$ltp_supervisor" 2>/dev/null || :
			"$ltp_bb" sleep .2 || :
			kill -KILL "$ltp_supervisor" 2>/dev/null || :
			ltp_reap_supervisor "$ltp_supervisor" || :
			return 1
		fi
	done
	case "$ltp_child" in
		''|*[!0-9]*|0|1)
			echo "LTP runner: invalid process group for $ltp_name; stopping"
			ltp_reap_supervisor "$ltp_supervisor" || :
			return 1
			;;
	esac

	ltp_count=0
	while ! kill -0 -"$ltp_child" 2>/dev/null; do
		set -- "$ltp_work"/status-*
		[ ! -f "$1" ] || break
		ltp_count=$((ltp_count + 1))
		if [ "$ltp_count" -gt 20 ] || ! "$ltp_bb" sleep .1; then
			kill -TERM -"$ltp_child" 2>/dev/null || :
			"$ltp_bb" sleep .2 || :
			kill -KILL -"$ltp_child" 2>/dev/null || :
			echo "LTP runner: $ltp_name process group was not established; stopping"
			ltp_reap_supervisor "$ltp_supervisor" || :
			return 1
		fi
	done

	# Wait for the watcher rather than the case supervisor: watcher exit must
	# return control so the runner can terminate a blocked case group.
	"$ltp_bb" setsid "$ltp_bb" sh "$ltp_watchdog_script" \
		"$ltp_bb" "$ltp_work" "$ltp_child" &
	ltp_watchdog=$!
	ltp_count=0
	while [ ! -f "$ltp_work/watcher-ready" ]; do
		ltp_count=$((ltp_count + 1))
		if [ "$ltp_count" -ge 30 ] ||
			! kill -0 "$ltp_watchdog" 2>/dev/null ||
			! "$ltp_bb" sleep .1; then
			echo "LTP runner: reason=watcher_ready_wait case=$ltp_name watcher=$ltp_watchdog polls=$ltp_count"
			: > "$ltp_work/watch-error"
			kill -TERM -"$ltp_child" 2>/dev/null || :
			"$ltp_bb" sleep .2 || :
			kill -KILL -"$ltp_child" 2>/dev/null || :
			kill -KILL -"$ltp_watchdog" 2>/dev/null || :
			kill -KILL "$ltp_supervisor" 2>/dev/null || :
			ltp_reap_supervisor "$ltp_supervisor" || :
			return 1
		fi
	done
	if ! : > "$ltp_work/watchdog-$ltp_watchdog"; then
		echo "LTP runner: reason=watcher_pid_write case=$ltp_name watcher=$ltp_watchdog"
		: > "$ltp_work/watch-error"
		kill -TERM -"$ltp_child" 2>/dev/null || :
		"$ltp_bb" sleep .2 || :
		kill -KILL -"$ltp_child" 2>/dev/null || :
		kill -KILL -"$ltp_watchdog" 2>/dev/null || :
		kill -KILL "$ltp_supervisor" 2>/dev/null || :
		ltp_reap_supervisor "$ltp_supervisor" || :
		return 1
	fi

	ltp_watchdog_wait_status=0
	wait "$ltp_watchdog"
	ltp_watchdog_wait_status=$?
	if [ "$ltp_watchdog_wait_status" -ne 0 ]; then
		: > "$ltp_work/watch-error"
	fi
	ltp_timer=
	ltp_timer_count=0
	for ltp_timer_file in "$ltp_work"/timer-[0-9]*; do
		[ -f "$ltp_timer_file" ] || continue
		ltp_timer_count=$((ltp_timer_count + 1))
		ltp_timer_candidate=${ltp_timer_file##*/timer-}
		case "$ltp_timer_candidate" in
			''|*[!0-9]*|0|1) ltp_unconfirmed invalid_timer_pid ;;
			*)
				[ -z "$ltp_timer" ] ||
					ltp_unconfirmed duplicate_timer_pid
				ltp_timer=$ltp_timer_candidate
				;;
		esac
	done
	[ "$ltp_timer_count" -eq 1 ] || ltp_unconfirmed "timer_count:$ltp_timer_count"
	if [ "$ltp_watchdog_wait_status" -ne 0 ] ||
		[ -f "$ltp_work/watch-error" ]; then
		ltp_unconfirmed watcher_error
		ltp_event=watch_failure
	elif [ -f "$ltp_work/completed" ]; then
		ltp_event=completed
	elif [ -f "$ltp_work/deadline" ]; then
		ltp_event=deadline
	else
		ltp_unconfirmed missing_decision
		ltp_event=watch_failure
	fi

	set -- "$ltp_work"/timerstatus-*
	if [ -f "$1" ]; then
		ltp_timer_status=${1##*/timerstatus-}
		case "$ltp_timer_status" in 0|42) ;; *) ltp_unconfirmed invalid_timer_status ;; esac
		[ "$ltp_event" != deadline ] || [ "$ltp_timer_status" = 0 ] || ltp_unconfirmed deadline_timer
		[ "$ltp_timer_status" != 42 ] || [ "$ltp_event" = completed ] || ltp_unconfirmed cancel_event
		if [ "$ltp_event" = completed ] && [ "$ltp_timer_status" = 0 ]; then
			echo "LTP runner: completion and deadline raced for $ltp_name"
			ltp_unconfirmed completion_race
		fi
	else
		ltp_unconfirmed missing_timer_status
	fi
	ltp_count=0
	if kill -0 -"$ltp_watchdog" 2>/dev/null; then
		kill -KILL -"$ltp_watchdog" 2>/dev/null || :
		"$ltp_bb" sleep .1 || ltp_unconfirmed "watcher_cleanup_sleep:$?"
		kill -0 -"$ltp_watchdog" 2>/dev/null &&
			ltp_unconfirmed watcher_group_alive
	fi

	ltp_deadline_raced=0
	if [ "$ltp_event" = deadline ]; then
		[ ! -f "$ltp_work/deadline-raced" ] || ltp_deadline_raced=1
	fi
	if kill -0 -"$ltp_child" 2>/dev/null; then
		kill -TERM -"$ltp_child" 2>/dev/null || :
		"$ltp_bb" sleep .2 || ltp_unconfirmed "case_cleanup_sleep:$?"
		if kill -0 -"$ltp_child" 2>/dev/null; then
			kill -KILL -"$ltp_child" 2>/dev/null || :
		fi
	fi
	ltp_count=0
	while kill -0 -"$ltp_child" 2>/dev/null; do
		ltp_count=$((ltp_count + 1))
		if [ "$ltp_count" -gt 20 ] || ! "$ltp_bb" sleep .1; then
			echo "LTP runner: cannot confirm group cleanup for $ltp_name; stopping pgid=$ltp_child polls=$ltp_count"
			kill -KILL "$ltp_supervisor" 2>/dev/null || :
			ltp_reap_supervisor "$ltp_supervisor" || :
			return 1
		fi
	done
	ltp_supervisor_wait_status=0
	ltp_reap_supervisor "$ltp_supervisor"
	ltp_supervisor_wait_status=$?
	if [ "$ltp_supervisor_wait_status" -ne 0 ]; then
		ltp_unconfirmed supervisor_wait
	fi
	ltp_count=0
	while :; do
		set -- "$ltp_work"/status-*
		[ ! -f "$1" ] || break
		ltp_count=$((ltp_count + 1))
		if [ "$ltp_count" -gt 20 ] || ! "$ltp_bb" sleep .1; then
			echo "LTP runner: actual status unknown for $ltp_name; stopping supervisor=$ltp_supervisor wait=$ltp_supervisor_wait_status polls=$ltp_count"
			return 1
		fi
	done
	ltp_result=${1##*/status-}
	case "$ltp_result" in
		''|*[!0-9]*) echo "LTP runner: invalid status for $ltp_name; stopping"; return 1 ;;
	esac
	if [ "$ltp_event" = deadline ]; then
		echo "TIMEOUT LTP CASE $ltp_name: deadline observed; exit may have raced"
		# A normal-looking exit at the boundary cannot be attributed to
		# the deadline or to the case itself.
		if [ "$ltp_deadline_raced" -ne 0 ]; then ltp_unconfirmed deadline_raced; fi
		case "$ltp_result" in
			137|143) ;;
			*) ltp_deadline_raced=1; ltp_unconfirmed deadline_exit_status ;;
		esac
		if [ "$ltp_deadline_raced" -ne 0 ]; then
			echo "LTP runner: deadline and exit ordering unknown for $ltp_name"
		fi
	fi
	echo "FAIL LTP CASE $ltp_name : $ltp_result"
	if [ -n "$ltp_reasons" ]; then
		echo "LTP runner: monitoring or cleanup unconfirmed for $ltp_name (event=$ltp_event timer=$ltp_timer_status); stopping reason=$ltp_reasons scheduler=$$ pgid=$ltp_child watcher=$ltp_watchdog watcher_wait=$ltp_watchdog_wait_status timer_pid=${ltp_timer:-unknown} supervisor=$ltp_supervisor supervisor_wait=$ltp_supervisor_wait_status"
		return 1
	fi
	"$ltp_bb" rm -rf "$ltp_work"
	return 0
}

ltp_sequence=0
ltp_bb="$1/busybox"
ltp_watchdog_script=$2
for ltp_path in ltp/testcases/bin/*; do
	[ -f "$ltp_path" ] || continue
	run_bounded_ltp_case "$ltp_path" || exit 1
done
LTP_RUNNER
	if [ "$?" -ne 0 ]; then
		echo "LTP runner: cannot write scheduler; stopping"
		return 1
	fi
	for libc_dir in /musl /glibc; do
		[ -f "$libc_dir/ltp_testcode.sh" ] || continue
		activate_libc "$libc_dir"
		cd "$libc_dir" || return 1
		echo "#### OS COMP TEST GROUP START ltp-${libc_dir#/} ####"
		/bin/sh "$ltp_runner_dir/runner" "$libc_dir" "$ltp_runner_dir/watcher" || {
			echo "LTP runner: scheduler_status=$? libc=${libc_dir#/}"
			echo "#### OS COMP TEST GROUP END ltp-${libc_dir#/} ####"
			echo "LTP runner stopped; remaining cases and groups were not run."
			return 1
		}
		echo "#### OS COMP TEST GROUP END ltp-${libc_dir#/} ####"
	done
	/musl/busybox rm -rf "$ltp_runner_dir"
}

for libc_dir in /musl /glibc; do
	prepare_libc "$libc_dir"
	echo "#### OS COMP TEST LIBC START $libc_dir ####"
done

run_test_group() {
	test_script=$1
	for libc_dir in /musl /glibc; do
		[ -f "$libc_dir/$test_script" ] || continue
		runtime_libc="$libc_dir"
		# The basic test binaries use glibc even under /musl/basic.
		[ "$test_script" = basic_testcode.sh ] && runtime_libc=/glibc
		activate_libc "$runtime_libc"
		cd "$libc_dir" || continue
		echo "#### Running $libc_dir/$test_script ####"
		sh "$test_script"
		status=$?
		if [ "$status" -ne 0 ]; then
			echo "#### $libc_dir/$test_script exited with status $status ####"
		fi
	done
}

deferred_lmbench=
for test_path in /musl/*_testcode.sh; do
	case "${test_path##*/}" in
		ltp_testcode.sh|unixbench_testcode.sh) continue ;;
		lmbench_testcode.sh)
			# LA calibration can exhaust the run before Lua, netperf and LTP.
			if [ "$test_arch" = loongarch64 ]; then
				deferred_lmbench=${test_path##*/}
				continue
			fi
			;;
	esac
	run_test_group "${test_path##*/}"
done

run_bounded_ltp || exit 1
[ -z "$deferred_lmbench" ] || run_test_group "$deferred_lmbench"
[ ! -f /musl/unixbench_testcode.sh ] || run_test_group unixbench_testcode.sh

for libc_dir in /musl /glibc; do
	echo "#### OS COMP TEST LIBC END $libc_dir ####"
done

echo "All compatibility test scripts have finished."
