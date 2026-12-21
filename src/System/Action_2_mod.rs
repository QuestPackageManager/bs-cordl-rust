use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Action_2")]
cordl_type! {
    #[il2cpp("System", "Action`2", feature = "System+Action_2")]
    class Action_2<T1, T2>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg1: T1, arg2: T2);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
