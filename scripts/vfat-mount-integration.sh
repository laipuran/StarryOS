#!/bin/sh

vfat_mountpoint=/tmp/starry-vfat-mount-check
vfat_expected='StarryOS VFAT mount verification'
test_busybox=/glibc/busybox
status=0

echo '#### VFAT MOUNT INTEGRATION START ####'
if ! "$test_busybox" mkdir "$vfat_mountpoint"; then
	echo 'VFAT mount integration FAIL: cannot create mountpoint'
	status=1
elif [ -e "$vfat_mountpoint/mount-marker.txt" ]; then
	echo 'VFAT mount integration FAIL: marker exists before mount'
	status=1
elif "$test_busybox" mount -t vfat /dev/vda2 "$vfat_mountpoint"; then
	vfat_actual=$("$test_busybox" cat "$vfat_mountpoint/mount-marker.txt" 2>/dev/null || true)
	if [ "$vfat_actual" != "$vfat_expected" ]; then
		echo "VFAT mount integration FAIL: unexpected mounted content: $vfat_actual"
		status=1
	fi
	if ! "$test_busybox" umount "$vfat_mountpoint"; then
		echo 'VFAT mount integration FAIL: umount returned failure'
		status=1
	elif [ -e "$vfat_mountpoint/mount-marker.txt" ]; then
		echo 'VFAT mount integration FAIL: VFAT content remains visible after umount'
		status=1
	fi
	if [ "$status" -eq 0 ]; then
		echo 'VFAT mount content and post-unmount state: PASS'
	fi
else
	echo 'VFAT mount integration FAIL: mount syscall failed'
	status=1
fi
echo '#### VFAT MOUNT INTEGRATION END ####'

exit "$status"
