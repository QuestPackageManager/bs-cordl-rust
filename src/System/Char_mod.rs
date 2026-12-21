use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Char")]
cordl_type! {
    #[il2cpp("System", "Char", feature = "System+Char")]
    struct Char {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<char>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<char>,
        }
        fields {
            pub m_value: u16,
        }
        methods {
            static fn CheckLetter(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn CheckLetterOrDigit(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn CheckNumber(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn CheckPunctuation(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn CheckSeparator(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo__cordl_char1(value: char) -> i32 = "CompareTo";
            static fn ConvertFromUtf32(utf32: i32) -> __il::Gc<__il::Il2CppString>;
            static fn ConvertToUtf32(highSurrogate: char, lowSurrogate: char) -> i32;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals__cordl_char1(obj: char) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn GetLatin1UnicodeCategory(ch: char) -> crate::System::Globalization::UnicodeCategory;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            static fn GetUnicodeCategory_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> crate::System::Globalization::UnicodeCategory = "GetUnicodeCategory";
            static fn GetUnicodeCategory__cordl_char0(c: char) -> crate::System::Globalization::UnicodeCategory = "GetUnicodeCategory";
            static fn IsAscii(ch: char) -> bool;
            static fn IsControl(c: char) -> bool;
            static fn IsDigit(c: char) -> bool;
            static fn IsHighSurrogate_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsHighSurrogate";
            static fn IsHighSurrogate__cordl_char0(c: char) -> bool = "IsHighSurrogate";
            static fn IsLatin1(ch: char) -> bool;
            static fn IsLetter(c: char) -> bool;
            static fn IsLetterOrDigit(c: char) -> bool;
            static fn IsLowSurrogate(c: char) -> bool;
            static fn IsLower(c: char) -> bool;
            static fn IsNumber_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsNumber";
            static fn IsNumber__cordl_char0(c: char) -> bool = "IsNumber";
            static fn IsPunctuation(c: char) -> bool;
            static fn IsSeparator(c: char) -> bool;
            static fn IsSeparatorLatin1(c: char) -> bool;
            static fn IsSurrogatePair(highSurrogate: char, lowSurrogate: char) -> bool;
            static fn IsSurrogate_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsSurrogate";
            static fn IsSurrogate__cordl_char0(c: char) -> bool = "IsSurrogate";
            static fn IsUpper(c: char) -> bool;
            static fn IsWhiteSpaceLatin1(c: char) -> bool;
            static fn IsWhiteSpace_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsWhiteSpace";
            static fn IsWhiteSpace__cordl_char0(c: char) -> bool = "IsWhiteSpace";
            static fn Parse(s: __il::Gc<__il::Il2CppString>) -> char;
            inst fn System_IConvertible_ToBoolean(provider: __il::Gc<crate::System::IFormatProvider>) -> bool = "System.IConvertible.ToBoolean";
            inst fn System_IConvertible_ToByte(provider: __il::Gc<crate::System::IFormatProvider>) -> u8 = "System.IConvertible.ToByte";
            inst fn System_IConvertible_ToChar(provider: __il::Gc<crate::System::IFormatProvider>) -> char = "System.IConvertible.ToChar";
            inst fn System_IConvertible_ToDateTime(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTime = "System.IConvertible.ToDateTime";
            inst fn System_IConvertible_ToDecimal(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Decimal = "System.IConvertible.ToDecimal";
            inst fn System_IConvertible_ToDouble(provider: __il::Gc<crate::System::IFormatProvider>) -> f64 = "System.IConvertible.ToDouble";
            inst fn System_IConvertible_ToInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> i16 = "System.IConvertible.ToInt16";
            inst fn System_IConvertible_ToInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> i32 = "System.IConvertible.ToInt32";
            inst fn System_IConvertible_ToInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> i64 = "System.IConvertible.ToInt64";
            inst fn System_IConvertible_ToSByte(provider: __il::Gc<crate::System::IFormatProvider>) -> i8 = "System.IConvertible.ToSByte";
            inst fn System_IConvertible_ToSingle(provider: __il::Gc<crate::System::IFormatProvider>) -> f32 = "System.IConvertible.ToSingle";
            inst fn System_IConvertible_ToType(_cordl_type: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppObject> = "System.IConvertible.ToType";
            inst fn System_IConvertible_ToUInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> u16 = "System.IConvertible.ToUInt16";
            inst fn System_IConvertible_ToUInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> u32 = "System.IConvertible.ToUInt32";
            inst fn System_IConvertible_ToUInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> u64 = "System.IConvertible.ToUInt64";
            static fn ToLowerInvariant(c: char) -> char;
            static fn ToLower_CultureInfo0(c: char, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> char = "ToLower";
            static fn ToLower__cordl_char1(c: char) -> char = "ToLower";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider1(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString__cordl_char2(c: char) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToUpperInvariant(c: char) -> char;
            static fn ToUpper_CultureInfo0(c: char, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> char = "ToUpper";
            static fn ToUpper__cordl_char1(c: char) -> char = "ToUpper";
            static fn TryParse(s: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<char>) -> bool;
        }
    }
}
