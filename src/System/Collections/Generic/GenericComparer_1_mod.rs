use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+GenericComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "GenericComparer`1", feature = "System+Collections+Generic+GenericComparer_1")]
    class GenericComparer_1<T>: crate::System::Collections::Generic::Comparer_1<T> {
        methods {
            virtual(6) fn Compare(x: T, y: T) -> i32;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
