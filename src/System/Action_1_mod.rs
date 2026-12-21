use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Action_1")]
cordl_type! {
    #[il2cpp("System", "Action`1", feature = "System+Action_1")]
    class Action_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(obj: T);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
