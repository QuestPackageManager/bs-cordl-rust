use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ReadOnlyMemory_1")]
cordl_type! {
    #[il2cpp("System", "ReadOnlyMemory`1", feature = "System+ReadOnlyMemory_1")]
    struct ReadOnlyMemory_1<T> {
        implements {
            crate::System::IEquatable_1<crate::System::ReadOnlyMemory_1<T>>,
        }
        fields {
            pub _object: __il::Gc<__il::Il2CppObject>,
            pub _index: i32,
            pub _length: i32,
        }
        methods {
            static fn CombineHashCodes_i32_1(h1: i32, h2: i32, h3: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_0(left: i32, right: i32) -> i32 = "CombineHashCodes";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ReadOnlyMemory_1_1(other: crate::System::ReadOnlyMemory_1<T>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetObjectStartLength(start: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn Slice(start: i32) -> crate::System::ReadOnlyMemory_1<T>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_1(array: __il::Gc<__il::Il2CppArray<T>>, start: i32, length: i32) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_i32_2(obj: __il::Gc<__il::Il2CppObject>, start: i32, length: i32) = ".ctor";
            inst fn get_Length() -> i32;
            inst fn get_Span() -> crate::System::ReadOnlySpan_1<T>;
        }
    }
}
