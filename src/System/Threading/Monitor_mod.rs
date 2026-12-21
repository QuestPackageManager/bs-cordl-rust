use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Monitor")]
cordl_type! {
    #[il2cpp("System.Threading", "Monitor", feature = "System+Threading+Monitor")]
    class Monitor: __il::Il2CppObject {
        methods {
            static fn Enter_ByRefMut1(obj: __il::Gc<__il::Il2CppObject>, lockTaken: __il::ByRefMut<bool>) = "Enter";
            static fn Enter_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) = "Enter";
            static fn Exit(obj: __il::Gc<__il::Il2CppObject>);
            static fn Monitor_pulse(obj: __il::Gc<__il::Il2CppObject>);
            static fn Monitor_pulse_all(obj: __il::Gc<__il::Il2CppObject>);
            static fn Monitor_test_synchronised(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn Monitor_wait(obj: __il::Gc<__il::Il2CppObject>, ms: i32) -> bool;
            static fn ObjPulse(obj: __il::Gc<__il::Il2CppObject>);
            static fn ObjPulseAll(obj: __il::Gc<__il::Il2CppObject>);
            static fn ObjWait(exitContext: bool, millisecondsTimeout: i32, obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn Pulse(obj: __il::Gc<__il::Il2CppObject>);
            static fn PulseAll(obj: __il::Gc<__il::Il2CppObject>);
            static fn ReliableEnter(obj: __il::Gc<__il::Il2CppObject>, lockTaken: __il::ByRefMut<bool>);
            static fn ReliableEnterTimeout(obj: __il::Gc<__il::Il2CppObject>, timeout: i32, lockTaken: __il::ByRefMut<bool>);
            static fn ThrowLockTakenException();
            static fn TryEnter(obj: __il::Gc<__il::Il2CppObject>, lockTaken: __il::ByRefMut<bool>);
            static fn Wait_Il2CppObject_i32_1(obj: __il::Gc<__il::Il2CppObject>, millisecondsTimeout: i32) -> bool = "Wait";
            static fn Wait__cordl_bool0(obj: __il::Gc<__il::Il2CppObject>, millisecondsTimeout: i32, exitContext: bool) -> bool = "Wait";
            static fn try_enter_with_atomic_var(obj: __il::Gc<__il::Il2CppObject>, millisecondsTimeout: i32, lockTaken: __il::ByRefMut<bool>);
        }
    }
}
