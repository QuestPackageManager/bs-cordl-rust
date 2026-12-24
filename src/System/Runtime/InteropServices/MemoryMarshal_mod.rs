use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+MemoryMarshal")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "MemoryMarshal", feature = "System+Runtime+InteropServices+MemoryMarshal")]
    class MemoryMarshal: __il::Il2CppObject {
        methods {
            static fn AsBytes_ReadOnlySpan_1_1<T>(span: crate::System::ReadOnlySpan_1<T>) -> crate::System::ReadOnlySpan_1<u8> = "AsBytes";
            static fn AsBytes_Span_1_0<T>(span: crate::System::Span_1<T>) -> crate::System::Span_1<u8> = "AsBytes";
            static fn AsMemory<T>(memory: crate::System::ReadOnlyMemory_1<T>) -> crate::System::Memory_1<T>;
            static fn Cast<TFrom, TTo>(span: crate::System::Span_1<TFrom>) -> crate::System::Span_1<TTo>;
            static fn CreateReadOnlySpan<T>(reference: __il::ByRefMut<T>, length: i32) -> crate::System::ReadOnlySpan_1<T>;
            static fn GetNonNullPinnableReference_ReadOnlySpan_1_1<T>(span: crate::System::ReadOnlySpan_1<T>) -> T as __il::ByRefMut<T> = "GetNonNullPinnableReference";
            static fn GetNonNullPinnableReference_Span_1_0<T>(span: crate::System::Span_1<T>) -> T as __il::ByRefMut<T> = "GetNonNullPinnableReference";
            static fn GetReference_ReadOnlySpan_1_1<T>(span: crate::System::ReadOnlySpan_1<T>) -> T as __il::ByRefMut<T> = "GetReference";
            static fn GetReference_Span_1_0<T>(span: crate::System::Span_1<T>) -> T as __il::ByRefMut<T> = "GetReference";
            static fn TryGetArray<T>(memory: crate::System::ReadOnlyMemory_1<T>, segment: __il::ByRefMut<crate::System::ArraySegment_1<T>>) -> bool;
        }
    }
}
