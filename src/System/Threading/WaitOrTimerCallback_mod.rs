use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+WaitOrTimerCallback")]
cordl_type! {
    #[il2cpp("System.Threading", "WaitOrTimerCallback", feature = "System+Threading+WaitOrTimerCallback")]
    class WaitOrTimerCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(state: __il::Gc<__il::Il2CppObject>, timedOut: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
