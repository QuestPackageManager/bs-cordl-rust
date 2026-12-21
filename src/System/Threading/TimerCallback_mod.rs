use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+TimerCallback")]
cordl_type! {
    #[il2cpp("System.Threading", "TimerCallback", feature = "System+Threading+TimerCallback")]
    class TimerCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(state: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
