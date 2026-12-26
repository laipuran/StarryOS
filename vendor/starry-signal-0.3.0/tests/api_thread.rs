// Modified by Team 又是内核 (2026) from starry-signal 0.3.0 (crates.io).
use axcpu::uspace::UserContext;
use starry_signal::{SignalDisposition, SignalInfo, SignalOSAction, SignalSet, Signo};

mod common;
use common::*;

#[test]
fn dequeue_signal() {
    let (proc, thr) = new_test_env();

    let sig1 = SignalInfo::new_user(Signo::SIGINT, 9, 9);
    assert!(thr.send_signal(sig1));

    let sig2 = SignalInfo::new_user(Signo::SIGTERM, 9, 9);
    assert_eq!(proc.send_signal(sig2), Some(TID));

    let mask = !SignalSet::default();
    assert_eq!(thr.dequeue_signal(&mask).unwrap().signo(), Signo::SIGINT);
    assert_eq!(thr.dequeue_signal(&mask).unwrap().signo(), Signo::SIGTERM);
    assert!(thr.dequeue_signal(&mask).is_none());
}

#[test]
fn enqueue_distinguishes_blocked_coalesced_and_ignored() {
    let (proc, thr) = new_test_env();
    let sig = SignalInfo::new_kernel(Signo::SIGUSR1);
    let mut blocked = SignalSet::default();
    blocked.add(sig.signo());
    thr.set_blocked(blocked);
    assert_eq!(proc.enqueue_signal(sig.clone()), (true, None));
    assert_eq!(proc.enqueue_signal(sig.clone()), (false, None));
    assert_eq!(thr.enqueue_signal(sig.clone()), (true, false));
    assert_eq!(thr.enqueue_signal(sig.clone()), (false, false));
    proc.actions.lock()[Signo::SIGUSR2].disposition = SignalDisposition::Ignore;
    let ignored = SignalInfo::new_kernel(Signo::SIGUSR2);
    assert_eq!(proc.enqueue_signal(ignored.clone()), (false, None));
    assert_eq!(thr.enqueue_signal(ignored), (false, false));
}

#[test]
fn stale_notification_does_not_hide_next_signal() {
    let (proc, thr) = new_test_env();
    assert!(thr.send_signal(SignalInfo::new_kernel(Signo::SIGUSR1)));
    assert_eq!(
        proc.send_signal(SignalInfo::new_kernel(Signo::SIGTERM)),
        Some(TID)
    );
    let mut uctx = UserContext::new(0, initial_sp().into(), 0);
    let (sig, action) = thr
        .check_signals(&mut uctx, None, |s| s.signo() != Signo::SIGUSR1)
        .unwrap();
    assert_eq!(sig.signo(), Signo::SIGTERM);
    assert_eq!(action, SignalOSAction::Terminate);
}

#[test]
fn handle_signal() {
    let (proc, thr) = new_test_env();

    let signo = Signo::SIGTERM;
    let sig = SignalInfo::new_user(signo, 9, 9);

    unsafe extern "C" fn test_handler(_: i32) {}
    proc.actions.lock()[signo].disposition = SignalDisposition::Handler(test_handler);

    let initial = UserContext::new(0, initial_sp().into(), 0);

    let mut uctx = initial;
    let restore_blocked = thr.blocked();
    let action = proc.actions.lock()[signo].clone();
    let result = thr.handle_signal(&mut uctx, restore_blocked, &sig, &action);

    assert_eq!(result, Some(SignalOSAction::Handler));
    assert_eq!(uctx.ip(), test_handler as *const () as usize);
    assert!(uctx.sp() < initial.sp());
    assert_eq!(uctx.arg0(), signo as usize);
}

#[test]
fn block_ignore_send_signal() {
    let (proc, thr) = new_test_env();

    let signo = Signo::SIGINT;
    let sig = SignalInfo::new_user(signo, 0, 1);
    assert!(thr.send_signal(sig.clone()));
    assert_eq!(
        thr.dequeue_signal(&!SignalSet::default()).unwrap().signo(),
        sig.signo()
    );

    proc.actions.lock()[signo].disposition = SignalDisposition::Ignore;
    assert!(!thr.send_signal(sig.clone()));
    assert!(!thr.pending().has(signo));

    let mut set = SignalSet::default();
    set.add(signo);
    thr.set_blocked(set);
    assert!(thr.signal_blocked(signo));
    assert!(!thr.send_signal(sig.clone()));
    assert!(!thr.pending().has(signo));

    proc.actions.lock()[signo].disposition = SignalDisposition::Default;
    assert!(!thr.send_signal(sig.clone()));
    assert!(thr.pending().has(signo));

    let empty = SignalSet::default();
    thr.set_blocked(empty);
    assert!(!thr.signal_blocked(signo));
}

#[test]
fn check_signals() {
    let (proc, thr) = new_test_env();

    let mut uctx = UserContext::new(0, 0.into(), 0);

    let signo = Signo::SIGTERM;
    let sig = SignalInfo::new_user(signo, 0, 1);

    assert_eq!(proc.send_signal(sig.clone()), Some(TID));
    let (si, _os_action) = thr.check_signals(&mut uctx, None, |_| true).unwrap();
    assert_eq!(si.signo(), signo);

    assert!(thr.send_signal(sig.clone()));
    let (si, _os_action) = thr.check_signals(&mut uctx, None, |_| true).unwrap();
    assert_eq!(si.signo(), signo);
}

#[test]
fn restore() {
    let (proc, thr) = new_test_env();

    let signo = Signo::SIGTERM;
    let sig = SignalInfo::new_user(signo, 0, 1);

    unsafe extern "C" fn test_handler(_: i32) {}
    proc.actions.lock()[signo].disposition = SignalDisposition::Handler(test_handler);

    let initial = UserContext::new(0x219, initial_sp().into(), 0);

    let mut uctx = initial;
    let restore_blocked = thr.blocked();
    let action = proc.actions.lock()[sig.signo()].clone();
    thr.handle_signal(&mut uctx, restore_blocked, &sig, &action);

    let new_sp = uctx.sp() + 8;
    uctx.set_sp(new_sp);
    thr.restore(&mut uctx);

    assert_eq!(uctx.ip(), initial.ip());
    assert_eq!(uctx.sp(), initial.sp());
}
