use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Predicate_1")]
cordl_type! {
    #[il2cpp("System", "Predicate`1", feature = "System+Predicate_1")]
    class Predicate_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(obj: T) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
