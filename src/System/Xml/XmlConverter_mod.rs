use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlConverter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlConverter", feature = "System+Xml+XmlConverter")]
    class XmlConverter: __il::Il2CppObject {
        methods {
            static fn IsNegativeZero_f32_0(value: f32) -> bool = "IsNegativeZero";
            static fn IsNegativeZero_f64_1(value: f64) -> bool = "IsNegativeZero";
            static fn IsWhitespace_Il2CppChar1(ch: __il::Il2CppChar) -> bool = "IsWhitespace";
            static fn IsWhitespace_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> bool = "IsWhitespace";
            static fn StripWhitespace(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ToAsciiChars(s: __il::Gc<__il::Il2CppString>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ToBoolean_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> bool = "ToBoolean";
            static fn ToBoolean_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> bool = "ToBoolean";
            static fn ToBytes(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ToCharsD2(value: i32, chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ToCharsD4(value: i32, chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ToCharsD7(value: i32, chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ToCharsR_i32_0(value: i32, chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToCharsR";
            static fn ToCharsR_i64_1(value: i64, chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToCharsR";
            static fn ToChars_DateTime_Il2CppArray8(value: crate::System::DateTime, chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToChars";
            static fn ToChars_Decimal_Il2CppArray6(value: crate::System::Decimal, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToChars";
            static fn ToChars_Il2CppArray_i32_Il2CppArray_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charOffset: i32) -> i32 = "ToChars";
            static fn ToChars__cordl_bool_Il2CppArray1(value: bool, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToChars";
            static fn ToChars_f32_Il2CppArray5(value: f32, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToChars";
            static fn ToChars_f64_Il2CppArray4(value: f64, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToChars";
            static fn ToChars_i32_Il2CppArray2(value: i32, chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToChars";
            static fn ToChars_i64_Il2CppArray3(value: i64, chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToChars";
            static fn ToChars_u64_Il2CppArray7(value: u64, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "ToChars";
            static fn ToDateTime_Il2CppArray_i32_i32_2(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> crate::System::DateTime = "ToDateTime";
            static fn ToDateTime_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime = "ToDateTime";
            static fn ToDateTime_i64_0(value: i64) -> crate::System::DateTime = "ToDateTime";
            static fn ToDecimal_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> crate::System::Decimal = "ToDecimal";
            static fn ToDecimal_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::Decimal = "ToDecimal";
            static fn ToDouble_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> f64 = "ToDouble";
            static fn ToDouble_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> f64 = "ToDouble";
            static fn ToGuid_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> crate::System::Guid = "ToGuid";
            static fn ToGuid_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::Guid = "ToGuid";
            static fn ToInfinity(isNegative: bool, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ToInt32D2(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ToInt32D4(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            static fn ToInt32D7(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            static fn ToInt32_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32 = "ToInt32";
            static fn ToInt32_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> i32 = "ToInt32";
            static fn ToInt64_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i64 = "ToInt64";
            static fn ToInt64_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> i64 = "ToInt64";
            static fn ToSingle_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> f32 = "ToSingle";
            static fn ToSingle_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> f32 = "ToSingle";
            static fn ToStringUnicode(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<__il::Il2CppString>;
            static fn ToString_DateTime11(value: crate::System::DateTime) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Decimal6(value: crate::System::Decimal) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Guid9(value: crate::System::Guid) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppArray13(objects: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppObject12(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_TimeSpan7(value: crate::System::TimeSpan) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_UniqueId8(value: __il::Gc<crate::System::Xml::UniqueId>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString__cordl_bool1(value: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_f32_4(value: f32) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_f64_5(value: f64) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_i32_2(value: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_i64_3(value: i64) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_u64_10(value: u64) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToTimeSpan_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> crate::System::TimeSpan = "ToTimeSpan";
            static fn ToTimeSpan_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::TimeSpan = "ToTimeSpan";
            static fn ToUInt64_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> u64 = "ToUInt64";
            static fn ToUInt64_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> u64 = "ToUInt64";
            static fn ToUniqueId_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<crate::System::Xml::UniqueId> = "ToUniqueId";
            static fn ToUniqueId_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::UniqueId> = "ToUniqueId";
            static fn ToZero(isNegative: bool, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn Trim(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn TryParseDateTime(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, result: __il::ByRefMut<crate::System::DateTime>) -> bool;
            static fn TryParseDouble(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, result: __il::ByRefMut<f64>) -> bool;
            static fn TryParseInt32(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, result: __il::ByRefMut<i32>) -> bool;
            static fn TryParseInt64(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, result: __il::ByRefMut<i64>) -> bool;
            static fn TryParseSingle(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, result: __il::ByRefMut<f32>) -> bool;
            static fn get_Base64Encoding() -> __il::Gc<crate::System::Text::Base64Encoding>;
            static fn get_UTF8Encoding() -> __il::Gc<crate::System::Text::UTF8Encoding>;
            static fn get_UnicodeEncoding() -> __il::Gc<crate::System::Text::UnicodeEncoding>;
        }
    }
}
