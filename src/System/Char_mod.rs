use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Char")]
cordl_type! {
    #[il2cpp("System", "Char", feature = "System+Char")]
    struct Char {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<__il::Il2CppChar>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<__il::Il2CppChar>,
        }
        fields {
            pub m_value: __il::Il2CppChar,
        }
        methods {
            static fn CheckLetter(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn CheckLetterOrDigit(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn CheckNumber(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn CheckPunctuation(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            static fn CheckSeparator(uc: crate::System::Globalization::UnicodeCategory) -> bool;
            inst fn CompareTo_Il2CppChar1(value: __il::Il2CppChar) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            static fn ConvertFromUtf32(utf32: i32) -> __il::Gc<__il::Il2CppString>;
            static fn ConvertToUtf32(highSurrogate: __il::Il2CppChar, lowSurrogate: __il::Il2CppChar) -> i32;
            inst fn Equals_Il2CppChar1(obj: __il::Il2CppChar) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn GetLatin1UnicodeCategory(ch: __il::Il2CppChar) -> crate::System::Globalization::UnicodeCategory;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            static fn GetUnicodeCategory_Il2CppChar0(c: __il::Il2CppChar) -> crate::System::Globalization::UnicodeCategory = "GetUnicodeCategory";
            static fn GetUnicodeCategory_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> crate::System::Globalization::UnicodeCategory = "GetUnicodeCategory";
            static fn IsAscii(ch: __il::Il2CppChar) -> bool;
            static fn IsControl(c: __il::Il2CppChar) -> bool;
            static fn IsDigit(c: __il::Il2CppChar) -> bool;
            static fn IsHighSurrogate_Il2CppChar0(c: __il::Il2CppChar) -> bool = "IsHighSurrogate";
            static fn IsHighSurrogate_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsHighSurrogate";
            static fn IsLatin1(ch: __il::Il2CppChar) -> bool;
            static fn IsLetter(c: __il::Il2CppChar) -> bool;
            static fn IsLetterOrDigit(c: __il::Il2CppChar) -> bool;
            static fn IsLowSurrogate(c: __il::Il2CppChar) -> bool;
            static fn IsLower(c: __il::Il2CppChar) -> bool;
            static fn IsNumber_Il2CppChar0(c: __il::Il2CppChar) -> bool = "IsNumber";
            static fn IsNumber_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsNumber";
            static fn IsPunctuation(c: __il::Il2CppChar) -> bool;
            static fn IsSeparator(c: __il::Il2CppChar) -> bool;
            static fn IsSeparatorLatin1(c: __il::Il2CppChar) -> bool;
            static fn IsSurrogatePair(highSurrogate: __il::Il2CppChar, lowSurrogate: __il::Il2CppChar) -> bool;
            static fn IsSurrogate_Il2CppChar0(c: __il::Il2CppChar) -> bool = "IsSurrogate";
            static fn IsSurrogate_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsSurrogate";
            static fn IsUpper(c: __il::Il2CppChar) -> bool;
            static fn IsWhiteSpaceLatin1(c: __il::Il2CppChar) -> bool;
            static fn IsWhiteSpace_Il2CppChar0(c: __il::Il2CppChar) -> bool = "IsWhiteSpace";
            static fn IsWhiteSpace_Il2CppString_i32_1(s: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "IsWhiteSpace";
            static fn Parse(s: __il::Gc<__il::Il2CppString>) -> __il::Il2CppChar;
            inst fn System_IConvertible_ToBoolean(provider: __il::Gc<crate::System::IFormatProvider>) -> bool = "System.IConvertible.ToBoolean";
            inst fn System_IConvertible_ToByte(provider: __il::Gc<crate::System::IFormatProvider>) -> u8 = "System.IConvertible.ToByte";
            inst fn System_IConvertible_ToChar(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Il2CppChar = "System.IConvertible.ToChar";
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
            static fn ToLowerInvariant(c: __il::Il2CppChar) -> __il::Il2CppChar;
            static fn ToLower_CultureInfo0(c: __il::Il2CppChar, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Il2CppChar = "ToLower";
            static fn ToLower_Il2CppChar1(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToLower";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider1(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppChar2(c: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToUpperInvariant(c: __il::Il2CppChar) -> __il::Il2CppChar;
            static fn ToUpper_CultureInfo0(c: __il::Il2CppChar, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Il2CppChar = "ToUpper";
            static fn ToUpper_Il2CppChar1(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToUpper";
            static fn TryParse(s: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Il2CppChar>) -> bool;
        }
    }
}
