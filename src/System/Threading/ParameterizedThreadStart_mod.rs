use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ParameterizedThreadStart")]
cordl_type! {
    #[il2cpp("System.Threading", "ParameterizedThreadStart", feature = "System+Threading+ParameterizedThreadStart")]
    class ParameterizedThreadStart: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(obj: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
