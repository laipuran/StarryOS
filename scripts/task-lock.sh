# Keep the locked open file description in the calling shell across exec.
exec 9<"$(dirname "$0")/.."
XTEST_TASK=$(python3 -B "$(dirname "$0")/task_lock.py")
export XTEST_TASK
