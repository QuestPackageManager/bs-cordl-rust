use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+__DTString")]
cordl_type! {
    #[il2cpp("System", "__DTString", feature = "System+__DTString")]
    struct __DTString {
        fields {
            pub Value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub Index: i32,
            pub m_current: __il::Il2CppChar,
            pub m_info: __il::Gc<crate::System::Globalization::CompareInfo>,
            pub m_checkDigitToken: bool,
        }
        methods {
            inst fn Advance(count: i32) -> bool;
            inst fn AtEnd() -> bool;
            inst fn ConsumeSubString(sub: crate::System::DTSubString);
            inst fn GetChar() -> __il::Il2CppChar;
            inst fn GetDigit() -> i32;
            inst fn GetNext() -> bool;
            inst fn GetNextDigit() -> bool;
            inst fn GetRegularToken(tokenType: __il::ByRefMut<crate::System::TokenType>, tokenValue: __il::ByRefMut<i32>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>);
            inst fn GetRepeatCount() -> i32;
            inst fn GetSeparatorToken(dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, indexBeforeSeparator: __il::ByRefMut<i32>, charBeforeSeparator: __il::ByRefMut<__il::Il2CppChar>) -> crate::System::TokenType;
            inst fn GetSubString() -> crate::System::DTSubString;
            inst fn MatchLongestWords(words: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, maxMatchStrLen: __il::ByRefMut<i32>) -> i32;
            inst fn MatchSpecifiedWord(target: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MatchSpecifiedWords(target: __il::Gc<__il::Il2CppString>, checkWordBoundary: bool, matchLength: __il::ByRefMut<i32>) -> bool;
            inst fn Match_Il2CppChar1(ch: __il::Il2CppChar) -> bool = "Match";
            inst fn Match_Il2CppString0(str: __il::Gc<__il::Il2CppString>) -> bool = "Match";
            inst fn RemoveLeadingInQuoteSpaces();
            inst fn RemoveTrailingInQuoteSpaces();
            inst fn SkipWhiteSpaceCurrent() -> bool;
            inst fn SkipWhiteSpaces();
            inst fn TrimTail();
            inst fn _ctor_ReadOnlySpan_1_DateTimeFormatInfo1(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) = ".ctor";
            inst fn _ctor__cordl_bool0(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, checkDigitToken: bool) = ".ctor";
            inst fn get_CompareInfo() -> __il::Gc<crate::System::Globalization::CompareInfo>;
            inst fn get_Length() -> i32;
        }
    }
}
