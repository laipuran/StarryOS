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
	if [ ! -e /etc/protocols ]; then
		# IANA protocol numbers for libc's files-based protocol database.
		printf '%s\n' \
			'ip 0 IP' 'hopopt 0 HOPOPT' 'icmp 1 ICMP' 'igmp 2 IGMP' \
			'ipencap 4 IP-ENCAP' 'tcp 6 TCP' 'egp 8 EGP' 'igp 9 IGP' \
			'udp 17 UDP' 'rdp 27 RDP' 'dccp 33 DCCP' 'ipv6 41 IPv6' \
			'ipv6-route 43 IPv6-Route' 'ipv6-frag 44 IPv6-Frag' \
			'rsvp 46 RSVP' 'gre 47 GRE' 'esp 50 IPSEC-ESP' 'ah 51 IPSEC-AH' \
			'ipv6-icmp 58 IPv6-ICMP icmpv6' 'ipv6-nonxt 59 IPv6-NoNxt' \
			'ipv6-opts 60 IPv6-Opts' 'ospf 89 OSPFIGP' 'pim 103 PIM' \
			'vrrp 112 VRRP' 'sctp 132 SCTP' 'udplite 136 UDPLite' \
			'raw 255 RAW' > /etc/protocols
	fi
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
	"$libc_busybox" ln -sf "$libc_busybox" /bin/true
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

mount_runner() {
	/musl/busybox mkdir /tmp/runner-disk || return 1
	# The local LA basic-test fixture can occupy vda before the runner disk.
	for partition in /dev/vdb1 /dev/vda1; do
		[ -e "$partition" ] || continue
		/musl/busybox mount -t vfat -o ro "$partition" /tmp/runner-disk || continue
		[ -f /tmp/runner-disk/runner ] && return 0
		/musl/busybox umount /tmp/runner-disk || return 1
	done
	return 1
}

if [ -n "$TEST_ONLY" ]; then
	case "$TEST_ONLY" in
		replay:musl|replay:glibc)
			libc_dir=/${TEST_ONLY#replay:}
			prepare_libc "$libc_dir"
			activate_libc "$libc_dir"
			mount_runner || exit 1
			cd "$libc_dir" || exit 1
			/bin/sh /tmp/runner-disk/guest.sh "$libc_dir"
			status=$?
			echo "REPLAY_STATUS=$status"
			exit "$status"
			;;
	esac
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
	if ! mount_runner; then
		echo "LTP runner: cannot mount auxiliary disk"
		return 1
	fi
	for libc_dir in /musl /glibc; do
		[ -f "$libc_dir/ltp_testcode.sh" ] || continue
		activate_libc "$libc_dir"
		cd "$libc_dir" || return 1
		echo "#### OS COMP TEST GROUP START ltp-${libc_dir#/} ####"
		if ! /tmp/runner-disk/runner; then
			echo "#### OS COMP TEST GROUP END ltp-${libc_dir#/} ####"
			echo "LTP runner stopped; remaining cases and groups were not run."
			return 1
		fi
		echo "#### OS COMP TEST GROUP END ltp-${libc_dir#/} ####"
	done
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
