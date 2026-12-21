use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Memory_1")]
cordl_type! {
    #[il2cpp("System", "Memory`1", feature = "System+Memory_1")]
    struct Memory_1<T> {
        implements {
            crate::System::IEquatable_1<crate::System::Memory_1<T>>,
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
            inst fn Equals_Memory_1_1(other: crate::System::Memory_1<T>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Pin() -> crate::System::Buffers::MemoryHandle;
            inst fn Slice_i32_0(start: i32) -> crate::System::Memory_1<T> = "Slice";
            inst fn Slice_i32_1(start: i32, length: i32) -> crate::System::Memory_1<T> = "Slice";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_1(array: __il::Gc<__il::Il2CppArray<T>>, start: i32, length: i32) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_i32_2(obj: __il::Gc<__il::Il2CppObject>, start: i32, length: i32) = ".ctor";
            inst fn get_Length() -> i32;
            inst fn get_Span() -> crate::System::Span_1<T>;
            static fn op_Implicit_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<T>>) -> crate::System::Memory_1<T> = "op_Implicit";
            static fn op_Implicit_Memory_1_1(memory: crate::System::Memory_1<T>) -> crate::System::ReadOnlyMemory_1<T> = "op_Implicit";
        }
    }
}
