use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Span_1")]
cordl_type! {
    #[il2cpp("System", "Span`1", feature = "System+Span_1")]
    struct Span_1<T> {
        fields {
            pub _pointer: crate::System::ByReference_1<T>,
            pub _length: i32,
        }
        methods {
            inst fn Clear();
            inst fn CopyTo(destination: crate::System::Span_1<T>);
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn Fill(value: T);
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetPinnableReference() -> T as __il::ByRefMut<T>;
            inst fn Slice_i32_0(start: i32) -> crate::System::Span_1<T> = "Slice";
            inst fn Slice_i32_1(start: i32, length: i32) -> crate::System::Span_1<T> = "Slice";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryCopyTo(destination: crate::System::Span_1<T>) -> bool;
            inst fn _ctor_ByRefMut_i32_3(ptr: __il::ByRefMut<T>, length: i32) = ".ctor";
            inst fn _ctor_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_1(array: __il::Gc<__il::Il2CppArray<T>>, start: i32, length: i32) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_2(pointer: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn get_Item(index: i32) -> T as __il::ByRefMut<T>;
            inst fn get_Length() -> i32;
            static fn op_Equality(left: crate::System::Span_1<T>, right: crate::System::Span_1<T>) -> bool;
            static fn op_Implicit_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<T>>) -> crate::System::Span_1<T> = "op_Implicit";
            static fn op_Implicit_Span_1_0(span: crate::System::Span_1<T>) -> crate::System::ReadOnlySpan_1<T> = "op_Implicit";
        }
    }
}
