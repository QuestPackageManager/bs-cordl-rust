use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CharUnicodeInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "CharUnicodeInfo", feature = "System+Globalization+CharUnicodeInfo")]
    class CharUnicodeInfo: __il::Il2CppObject {
        methods {
            static fn GetUnicodeCategory_Il2CppChar0(ch: __il::Il2CppChar) -> crate::System::Globalization::UnicodeCategory = "GetUnicodeCategory";
            static fn GetUnicodeCategory_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> crate::System::Globalization::UnicodeCategory = "GetUnicodeCategory";
            static fn GetUnicodeCategory_i32_2(codePoint: i32) -> crate::System::Globalization::UnicodeCategory = "GetUnicodeCategory";
            static fn InternalConvertToUtf32_ByRefMut1(s: __il::Gc<__il::Il2CppString>, index: i32, charLength: __il::ByRefMut<i32>) -> i32 = "InternalConvertToUtf32";
            static fn InternalConvertToUtf32_Il2CppString_i32_0(s: __il::Gc<__il::Il2CppString>, index: i32) -> i32 = "InternalConvertToUtf32";
            static fn InternalGetCategoryValue(ch: i32, offset: i32) -> u8;
            static fn InternalGetUnicodeCategory_ByRefMut1(str: __il::Gc<__il::Il2CppString>, index: i32, charLength: __il::ByRefMut<i32>) -> crate::System::Globalization::UnicodeCategory = "InternalGetUnicodeCategory";
            static fn InternalGetUnicodeCategory_Il2CppString_i32_0(value: __il::Gc<__il::Il2CppString>, index: i32) -> crate::System::Globalization::UnicodeCategory = "InternalGetUnicodeCategory";
            static fn IsCombiningCategory(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn IsWhiteSpace_Il2CppChar1(c: __il::Il2CppChar) -> bool = "IsWhiteSpace";
            static fn IsWhiteSpace_Il2CppString_i32_0(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsWhiteSpace";
            static fn get_CategoriesValue() -> crate::System::ReadOnlySpan_1<u8>;
            static fn get_CategoryLevel1Index() -> crate::System::ReadOnlySpan_1<u8>;
            static fn get_CategoryLevel2Index() -> crate::System::ReadOnlySpan_1<u8>;
            static fn get_CategoryLevel3Index() -> crate::System::ReadOnlySpan_1<u8>;
        }
    }
}
