use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Comparison_1")]
cordl_type! {
    #[il2cpp("System", "Comparison`1", feature = "System+Comparison_1")]
    class Comparison_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(x: T, y: T) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
