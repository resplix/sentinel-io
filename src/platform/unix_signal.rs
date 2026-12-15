use std::{io, mem::MaybeUninit, ptr};

use crate::signal::{ShutdownSignal, record};

pub(crate) fn install_shutdown_handlers() -> io::Result<()> {
    let previous_interrupt = inspect_action(libc::SIGINT)?;
    let previous_terminate = inspect_action(libc::SIGTERM)?;

    // SAFETY: sigaction uses integer fields and an opaque sigset_t. sigemptyset
    // below initializes the signal mask before the action is passed to libc.
    let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
    action.sa_sigaction = capture as *const () as libc::sighandler_t;
    action.sa_flags = libc::SA_RESTART;
    // SAFETY: Both calls receive pointers to live, correctly typed storage.
    unsafe {
        if libc::sigemptyset(&mut action.sa_mask) != 0 {
            return Err(io::Error::last_os_error());
        }
        // Preserve SIG_IGN (e.g. backgrounded/nohup processes) per POSIX convention.
        if previous_interrupt.sa_sigaction == libc::SIG_DFL
            && libc::sigaction(libc::SIGINT, &action, ptr::null_mut()) != 0
        {
            return Err(io::Error::last_os_error());
        }
        if previous_terminate.sa_sigaction == libc::SIG_DFL
            && libc::sigaction(libc::SIGTERM, &action, ptr::null_mut()) != 0
        {
            let install_error = io::Error::last_os_error();
            if previous_interrupt.sa_sigaction == libc::SIG_DFL
                && libc::sigaction(libc::SIGINT, &previous_interrupt, ptr::null_mut()) != 0
            {
                return Err(io::Error::other(format!(
                    "failed to install SIGTERM handler ({install_error}) and restore SIGINT handler ({})",
                    io::Error::last_os_error()
                )));
            }
            return Err(install_error);
        }
    }
    Ok(())
}

fn inspect_action(signal: libc::c_int) -> io::Result<libc::sigaction> {
    let mut action = MaybeUninit::<libc::sigaction>::uninit();
    // SAFETY: A null input queries the disposition into writable storage.
    if unsafe { libc::sigaction(signal, ptr::null(), action.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: sigaction initializes the output on success.
    let action = unsafe { action.assume_init() };
    if action.sa_sigaction != libc::SIG_DFL && action.sa_sigaction != libc::SIG_IGN {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("signal {signal} already has a custom disposition"),
        ));
    }
    Ok(action)
}

extern "C" fn capture(signal: libc::c_int) {
    match signal {
        libc::SIGINT => record(ShutdownSignal::Interrupt),
        libc::SIGTERM => record(ShutdownSignal::Terminate),
        _ => {}
    }
}
