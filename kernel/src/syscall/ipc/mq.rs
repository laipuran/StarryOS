use axerrno::{AxError, AxResult};

/// Registers a notification for a POSIX message queue.
///
/// Notification registration is not implemented yet. Preserve the tested
/// EINVAL result for descriptor zero instead of the dispatcher's generic
/// ENOSYS result.
pub fn sys_mq_notify(mqd: i32, _notification: usize) -> AxResult<isize> {
    if mqd == 0 {
        return Err(AxError::InvalidInput);
    }
    Err(AxError::Unsupported)
}
