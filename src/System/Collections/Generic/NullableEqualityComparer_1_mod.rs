use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+NullableEqualityComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "NullableEqualityComparer`1", feature = "System+Collections+Generic+NullableEqualityComparer_1")]
    class NullableEqualityComparer_1<T>: crate::System::Collections::Generic::EqualityComparer_1<crate::System::Nullable_1<T>> {
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(8) fn Equals_Nullable_1_Nullable_1_0(x: crate::System::Nullable_1<T>, y: crate::System::Nullable_1<T>) -> bool = "Equals";
            virtual(2) fn GetHashCode_1() -> i32 = "GetHashCode";
            virtual(9) fn GetHashCode_Nullable_1_0(obj: crate::System::Nullable_1<T>) -> i32 = "GetHashCode";
            virtual(10) fn IndexOf(array: __il::Gc<__il::Il2CppArray<crate::System::Nullable_1<T>>>, value: crate::System::Nullable_1<T>, startIndex: i32, count: i32) -> i32;
            virtual(11) fn LastIndexOf(array: __il::Gc<__il::Il2CppArray<crate::System::Nullable_1<T>>>, value: crate::System::Nullable_1<T>, startIndex: i32, count: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
