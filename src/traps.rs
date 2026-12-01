//! This module corresponds to `mach/mach_traps.h`.
use crate::error::mach_error_t;
use crate::kern_return::kern_return_t;
use crate::port::{mach_port_name_t, mach_port_t};
use core::ffi::c_int;

unsafe extern "C" {
    // libSystem updates the cached port in the child after fork.
    static mut mach_task_self_: mach_port_t;

    pub fn task_for_pid(
        target_tport: mach_port_name_t,
        pid: c_int,
        t: *mut mach_port_name_t,
    ) -> kern_return_t;

    pub fn task_name_for_pid(
        target_tport: mach_port_name_t,
        pid: c_int,
        tn: *mut mach_port_name_t,
    ) -> kern_return_t;

    pub fn mach_vm_reclaim_update_kernel_accounting_trap(
        target_tport: mach_port_name_t,
        bytes_reclaimed: *mut u64,
        next_deadline: *mut u64,
    ) -> mach_error_t;

    pub fn thread_set_x86_64_compat(enable: u32) -> kern_return_t;
}

/// Returns the name of libSystem's send right for the current task.
///
/// # Safety
///
/// libSystem must have initialized the task port in this process. The read of
/// `mach_task_self_` must not race with a write.
pub unsafe fn mach_task_self() -> mach_port_t {
    // SAFETY: The caller guarantees that the cached port is initialized and the read is race-free.
    unsafe { mach_task_self_ }
}

/// Returns the current task's port name.
///
/// # Safety
///
/// The caller must meet the requirements of [`mach_task_self`].
pub unsafe fn current_task() -> mach_port_t {
    // SAFETY: The caller upholds the contract of mach_task_self.
    unsafe { mach_task_self() }
}

#[cfg(test)]
mod tests {
    use crate::port::*;
    use crate::traps::*;

    #[test]
    fn mach_task_self_sanity() {
        unsafe {
            let this_task = mach_task_self();
            assert!(this_task != MACH_PORT_NULL);
            assert!(this_task != MACH_PORT_DEAD);
        }
    }
}
