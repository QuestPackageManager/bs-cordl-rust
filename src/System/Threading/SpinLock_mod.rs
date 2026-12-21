use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+SpinLock")]
cordl_type! {
    #[il2cpp("System.Threading", "SpinLock", feature = "System+Threading+SpinLock")]
    struct SpinLock {
        fields {
            pub m_owner: i32,
        }
        types {
            #[cfg(feature = "System+Threading+SpinLock+SystemThreading_SpinLockDebugView")]
            pub SystemThreading_SpinLockDebugView = crate::System::Threading::SpinLock_SystemThreading_SpinLockDebugView;
        }
        methods {
            inst fn ContinueTryEnter(millisecondsTimeout: i32, lockTaken: __il::ByRefMut<bool>);
            inst fn ContinueTryEnterWithThreadTracking(millisecondsTimeout: i32, startTime: u32, lockTaken: __il::ByRefMut<bool>);
            inst fn DecrementWaiters();
            inst fn Enter(lockTaken: __il::ByRefMut<bool>);
            inst fn ExitSlowPath(useMemoryBarrier: bool);
            inst fn Exit_0() = "Exit";
            inst fn Exit__cordl_bool1(useMemoryBarrier: bool) = "Exit";
            inst fn TryEnter(millisecondsTimeout: i32, lockTaken: __il::ByRefMut<bool>);
            inst fn _ctor(enableThreadOwnerTracking: bool) = ".ctor";
            inst fn get_IsHeldByCurrentThread() -> bool;
            inst fn get_IsThreadOwnerTrackingEnabled() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+SpinLock+SystemThreading_SpinLockDebugView")]
cordl_type! {
    #[il2cpp("System.Threading", "SpinLock/SystemThreading_SpinLockDebugView", feature = "System+Threading+SpinLock+SystemThreading_SpinLockDebugView")]
    class SpinLock_SystemThreading_SpinLockDebugView: __il::Il2CppObject {}
}
