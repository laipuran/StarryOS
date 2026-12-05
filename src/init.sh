#!/bin/sh

export HOME=/root

prepare_libc() {
	prepared_libc="$1"
	libc_busybox="$prepared_libc/busybox"

	if [ ! -x "$libc_busybox" ]; then
		echo "Missing test BusyBox: $libc_busybox"
		return 1
	fi

	for applet in $("$libc_busybox" --list); do
		[ -e "$prepared_libc/$applet" ] || "$libc_busybox" ln -s "$libc_busybox" "$prepared_libc/$applet"
	done
	if [ "$prepared_libc" = /musl ]; then
		case $("$libc_busybox" uname -m) in
			riscv64) musl_loaders='ld-musl-riscv64.so.1 ld-musl-riscv64-sf.so.1' ;;
			loongarch64) musl_loaders='ld-musl-loongarch64.so.1' ;;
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
	"$libc_busybox" ln -sf "$libc_busybox" /bin/sh
	"$libc_busybox" ln -sf "$libc_busybox" /busybox
	"$libc_busybox" ln -sf "$libc_busybox" /usr/bin/env
	"$libc_busybox" ln -sfn "$activated_libc/lib" /lib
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
	basic_test=${TEST_ONLY#musl:}
	basic_test=${basic_test#glibc:}
	if [ "$basic_test" = basic_testcode.sh ]; then
		guest_arch=$(/glibc/busybox uname -m)
		case "$guest_arch" in
			riscv64)
				vfat_mountpoint=/tmp/starry-vfat-mount-check
				vfat_expected='StarryOS VFAT mount verification'
				echo '#### VFAT MOUNT INTEGRATION START ####'
				if ! mkdir "$vfat_mountpoint"; then
					echo 'VFAT mount integration FAIL: cannot create mountpoint'
					status=1
				elif [ -e "$vfat_mountpoint/mount-marker.txt" ]; then
					echo 'VFAT mount integration FAIL: marker exists before mount'
					status=1
				elif mount -t vfat /dev/vda2 "$vfat_mountpoint"; then
					vfat_actual=$(cat "$vfat_mountpoint/mount-marker.txt" 2>/dev/null || true)
					if [ "$vfat_actual" != "$vfat_expected" ]; then
						echo "VFAT mount integration FAIL: unexpected mounted content: $vfat_actual"
						status=1
					elif ! umount "$vfat_mountpoint"; then
						echo 'VFAT mount integration FAIL: umount returned failure'
						status=1
					elif [ -e "$vfat_mountpoint/mount-marker.txt" ]; then
						echo 'VFAT mount integration FAIL: VFAT content remains visible after umount'
						status=1
					else
						echo 'VFAT mount content and post-unmount state: PASS'
					fi
				else
					echo 'VFAT mount integration FAIL: mount syscall failed'
					status=1
				fi
				echo '#### VFAT MOUNT INTEGRATION END ####'
				;;
			loongarch64)
				echo 'Skipping RV-only VFAT integration check on LoongArch'
				;;
			*)
				echo "VFAT integration check cannot determine guest architecture: $guest_arch"
				status=1
				;;
		esac
	fi
	if [ "$found_test" -eq 0 ]; then
		echo "No test script named $TEST_ONLY found under $test_libcs"
		exit 2
	fi
	exit "$status"
fi

for libc_dir in /musl /glibc; do
	prepare_libc "$libc_dir"
	echo "#### OS COMP TEST LIBC START $libc_dir ####"
done

for test_path in /musl/*_testcode.sh; do
	test_script="${test_path##*/}"
	[ "$test_script" = ltp_testcode.sh ] && continue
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
done

for libc_dir in /musl /glibc; do
	activate_libc "$libc_dir"
	cd "$libc_dir" || continue
	echo "#### Running $libc_dir/ltp_testcode.sh ####"
	sh ltp_testcode.sh
	echo "#### OS COMP TEST LIBC END $libc_dir ####"
done

echo "All compatibility test scripts have finished."
