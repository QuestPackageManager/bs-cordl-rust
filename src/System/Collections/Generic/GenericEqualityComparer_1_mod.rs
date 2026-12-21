use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+GenericEqualityComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "GenericEqualityComparer`1", feature = "System+Collections+Generic+GenericEqualityComparer_1")]
    class GenericEqualityComparer_1<T>: crate::System::Collections::Generic::EqualityComparer_1<T> {
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(8) fn Equals_T_T0(x: T, y: T) -> bool = "Equals";
            virtual(2) fn GetHashCode_1() -> i32 = "GetHashCode";
            virtual(9) fn GetHashCode_T0(obj: T) -> i32 = "GetHashCode";
            virtual(10) fn IndexOf(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) -> i32;
            virtual(11) fn LastIndexOf(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
