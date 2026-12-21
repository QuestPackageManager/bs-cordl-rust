use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+ObjectComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "ObjectComparer`1", feature = "System+Collections+Generic+ObjectComparer_1")]
    class ObjectComparer_1<T>: crate::System::Collections::Generic::Comparer_1<T> {
        methods {
            virtual(6) fn Compare(x: T, y: T) -> i32;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
