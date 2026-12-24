use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MemoryExtensions")]
cordl_type! {
    #[il2cpp("System", "MemoryExtensions", feature = "System+MemoryExtensions")]
    class MemoryExtensions: __il::Il2CppObject {
        methods {
            static fn AsSpan_Il2CppArray4<T>(array: __il::Gc<__il::Il2CppArray<T>>) -> crate::System::Span_1<T> = "AsSpan";
            static fn AsSpan_Il2CppArray_i32_0<T>(array: __il::Gc<__il::Il2CppArray<T>>, start: i32) -> crate::System::Span_1<T> = "AsSpan";
            static fn AsSpan_Il2CppArray_i32_i32_5<T>(array: __il::Gc<__il::Il2CppArray<T>>, start: i32, length: i32) -> crate::System::Span_1<T> = "AsSpan";
            static fn AsSpan_Il2CppString1(text: __il::Gc<__il::Il2CppString>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar> = "AsSpan";
            static fn AsSpan_Il2CppString_i32_2(text: __il::Gc<__il::Il2CppString>, start: i32) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar> = "AsSpan";
            static fn AsSpan_Il2CppString_i32_i32_3(text: __il::Gc<__il::Il2CppString>, start: i32, length: i32) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar> = "AsSpan";
            static fn Contains_Il2CppChar1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: __il::Il2CppChar) -> bool = "Contains";
            static fn Contains_ReadOnlySpan_1_StringComparison0(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, comparisonType: crate::System::StringComparison) -> bool = "Contains";
            static fn CopyTo<T>(source: __il::Gc<__il::Il2CppArray<T>>, destination: crate::System::Span_1<T>);
            static fn EndsWith_ReadOnlySpan_1_ReadOnlySpan_1_1<T>(span: crate::System::ReadOnlySpan_1<T>, value: crate::System::ReadOnlySpan_1<T>) -> bool = "EndsWith";
            static fn EndsWith_StringComparison0(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, comparisonType: crate::System::StringComparison) -> bool = "EndsWith";
            static fn Equals(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, other: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, comparisonType: crate::System::StringComparison) -> bool;
            static fn EqualsOrdinal(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn EqualsOrdinalIgnoreCase(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn IndexOfAny<T>(span: crate::System::ReadOnlySpan_1<T>, values: crate::System::ReadOnlySpan_1<T>) -> i32;
            static fn IndexOf_ReadOnlySpan_1_ReadOnlySpan_1_StringComparison0(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, comparisonType: crate::System::StringComparison) -> i32 = "IndexOf";
            static fn IndexOf_ReadOnlySpan_1_T3<T>(span: crate::System::ReadOnlySpan_1<T>, value: T) -> i32 = "IndexOf";
            static fn IndexOf_Span_1_ReadOnlySpan_1_2<T>(span: crate::System::Span_1<T>, value: crate::System::ReadOnlySpan_1<T>) -> i32 = "IndexOf";
            static fn IndexOf_Span_1_T1<T>(span: crate::System::Span_1<T>, value: T) -> i32 = "IndexOf";
            static fn IsTypeComparableAsBytes<T>(_cordl_size: __il::ByRefMut<u64>) -> bool;
            static fn SequenceEqual<T>(span: crate::System::ReadOnlySpan_1<T>, other: crate::System::ReadOnlySpan_1<T>) -> bool;
            static fn StartsWith_ReadOnlySpan_1_ReadOnlySpan_1_1<T>(span: crate::System::ReadOnlySpan_1<T>, value: crate::System::ReadOnlySpan_1<T>) -> bool = "StartsWith";
            static fn StartsWith_StringComparison0(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, comparisonType: crate::System::StringComparison) -> bool = "StartsWith";
            static fn ToUpperInvariant(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, destination: crate::System::Span_1<__il::Il2CppChar>) -> i32;
            static fn Trim(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            static fn TrimEnd(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            static fn TrimStart(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
        }
    }
}
