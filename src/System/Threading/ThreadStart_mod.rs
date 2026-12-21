use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ThreadStart")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadStart", feature = "System+Threading+ThreadStart")]
    class ThreadStart: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
