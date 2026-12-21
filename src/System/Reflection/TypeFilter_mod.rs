use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+TypeFilter")]
cordl_type! {
    #[il2cpp("System.Reflection", "TypeFilter", feature = "System+Reflection+TypeFilter")]
    class TypeFilter: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(m: __il::Gc<crate::System::Type>, filterCriteria: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
