use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+SpanHelpers")]
cordl_type! {
    #[il2cpp("System", "SpanHelpers", feature = "System+SpanHelpers")]
    class SpanHelpers: __il::Il2CppObject {
        methods {
            static fn ClearWithReferences(ip: __il::ByRefMut<crate::System::IntPtr>, pointerSizeLength: u64);
            static fn ClearWithoutReferences(b: __il::ByRefMut<u8>, byteLength: u64);
            static fn EndsWithCultureHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>) -> bool;
            static fn EndsWithCultureIgnoreCaseHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>) -> bool;
            static fn EndsWithOrdinalIgnoreCaseHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn IndexOfAny_ByRefMut_i32_ByRefMut_i32_0(searchSpace: __il::ByRefMut<u8>, searchSpaceLength: i32, value: __il::ByRefMut<u8>, valueLength: i32) -> i32 = "IndexOfAny";
            static fn IndexOfAny_ByRefMut_i32_ByRefMut_i32_1<T>(searchSpace: __il::ByRefMut<T>, searchSpaceLength: i32, value: __il::ByRefMut<T>, valueLength: i32) -> i32 = "IndexOfAny";
            static fn IndexOfCultureHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>) -> i32;
            static fn IndexOfCultureIgnoreCaseHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>) -> i32;
            static fn IndexOfOrdinalHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, ignoreCase: bool) -> i32;
            static fn IndexOf_Il2CppChar_i32_2(searchSpace: __il::ByRefMut<__il::Il2CppChar>, value: __il::Il2CppChar, length: i32) -> i32 = "IndexOf";
            static fn IndexOf_T_i32_4<T>(searchSpace: __il::ByRefMut<T>, value: T, length: i32) -> i32 = "IndexOf";
            static fn IndexOf_i32_ByRefMut_i32_0(searchSpace: __il::ByRefMut<u8>, searchSpaceLength: i32, value: __il::ByRefMut<u8>, valueLength: i32) -> i32 = "IndexOf";
            static fn IndexOf_i32_ByRefMut_i32_3<T>(searchSpace: __il::ByRefMut<T>, searchSpaceLength: i32, value: __il::ByRefMut<T>, valueLength: i32) -> i32 = "IndexOf";
            static fn IndexOf_u8_i32_1(searchSpace: __il::ByRefMut<u8>, value: u8, length: i32) -> i32 = "IndexOf";
            static fn LastIndexOf(searchSpace: __il::ByRefMut<__il::Il2CppChar>, value: __il::Il2CppChar, length: i32) -> i32;
            static fn LocateFirstFoundChar_Vector_1_0(_cordl_match: crate::System::Numerics::Vector_1<u16>) -> i32 = "LocateFirstFoundChar";
            static fn LocateFirstFoundChar_u64_1(_cordl_match: u64) -> i32 = "LocateFirstFoundChar";
            static fn LocateLastFoundChar_Vector_1_0(_cordl_match: crate::System::Numerics::Vector_1<u16>) -> i32 = "LocateLastFoundChar";
            static fn LocateLastFoundChar_u64_1(_cordl_match: u64) -> i32 = "LocateLastFoundChar";
            static fn SequenceCompareTo(first: __il::ByRefMut<__il::Il2CppChar>, firstLength: i32, second: __il::ByRefMut<__il::Il2CppChar>, secondLength: i32) -> i32;
            static fn SequenceEqual_i32_1<T>(first: __il::ByRefMut<T>, second: __il::ByRefMut<T>, length: i32) -> bool = "SequenceEqual";
            static fn SequenceEqual_u64_0(first: __il::ByRefMut<u8>, second: __il::ByRefMut<u8>, length: u64) -> bool = "SequenceEqual";
            static fn StartsWithCultureHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>) -> bool;
            static fn StartsWithCultureIgnoreCaseHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>) -> bool;
            static fn StartsWithOrdinalIgnoreCaseHelper(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
        }
    }
}
