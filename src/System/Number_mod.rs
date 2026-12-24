use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Number")]
cordl_type! {
    #[il2cpp("System", "Number", feature = "System+Number")]
    class Number: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Number+NumberBuffer")]
            pub NumberBuffer = crate::System::Number_NumberBuffer;
        }
        methods {
            static fn DecimalToNumber(value: crate::System::Decimal, number: __il::ByRefMut<crate::System::Number_NumberBuffer>);
            static fn DigitsToInt(p: __il::Gc<__il::Il2CppObject>, count: i32) -> u32;
            static fn DoubleToNumber(value: f64, precision: i32, number: __il::ByRefMut<crate::System::Number_NumberBuffer>);
            static fn FindSection(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, section: i32) -> i32;
            static fn FormatCurrency(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn FormatDecimal(value: crate::System::Decimal, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatDouble_ByRefMut_f64_ReadOnlySpan_1_NumberFormatInfo1(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, value: f64, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppString> = "FormatDouble";
            static fn FormatDouble_f64_Il2CppString_NumberFormatInfo0(value: f64, format: __il::Gc<__il::Il2CppString>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppString> = "FormatDouble";
            static fn FormatExponent(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, value: i32, expChar: __il::Il2CppChar, minDigits: i32, positiveSign: bool);
            static fn FormatFixed(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, groupDigits: __il::Gc<__il::Il2CppArray<i32>>, sDecimal: __il::Gc<__il::Il2CppString>, sGroup: __il::Gc<__il::Il2CppString>);
            static fn FormatGeneral(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, expChar: __il::Il2CppChar, bSuppressScientific: bool);
            static fn FormatInt32(value: i32, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatInt64(value: i64, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatNumber(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn FormatPercent(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn FormatScientific(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, expChar: __il::Il2CppChar);
            static fn FormatSingle_ByRefMut_f32_ReadOnlySpan_1_NumberFormatInfo1(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, value: f32, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppString> = "FormatSingle";
            static fn FormatSingle_f32_Il2CppString_NumberFormatInfo0(value: f32, format: __il::Gc<__il::Il2CppString>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppString> = "FormatSingle";
            static fn FormatUInt32(value: u32, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatUInt64(value: u64, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
            static fn High32(value: u64) -> u32;
            static fn Int32ToHexChars(buffer: __il::Gc<__il::Il2CppObject>, value: u32, hexBase: i32, digits: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn Int32ToHexStr(value: i32, hexBase: __il::Il2CppChar, digits: i32) -> __il::Gc<__il::Il2CppString>;
            static fn Int32ToNumber(value: i32, number: __il::ByRefMut<crate::System::Number_NumberBuffer>);
            static fn Int64DivMod1E9(value: __il::ByRefMut<u64>) -> u32;
            static fn Int64ToHexStr(value: i64, hexBase: __il::Il2CppChar, digits: i32) -> __il::Gc<__il::Il2CppString>;
            static fn Int64ToNumber(input: i64, number: __il::ByRefMut<crate::System::Number_NumberBuffer>);
            static fn IsDigit(ch: i32) -> bool;
            static fn IsWhite(ch: i32) -> bool;
            static fn Low32(value: u64) -> u32;
            static fn MatchChars(p: __il::Gc<__il::Il2CppObject>, pEnd: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            static fn Mul32x32To64(a: u32, b: u32) -> u64;
            static fn Mul64Lossy(a: u64, b: u64, pexp: __il::ByRefMut<i32>) -> u64;
            static fn NegativeInt32ToDecStr(value: i32, digits: i32, sNegative: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn NegativeInt64ToDecStr(input: i64, digits: i32, sNegative: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn NumberBufferToDecimal(number: __il::ByRefMut<crate::System::Number_NumberBuffer>, value: __il::ByRefMut<crate::System::Decimal>) -> bool;
            static fn NumberBufferToDouble(number: __il::ByRefMut<crate::System::Number_NumberBuffer>, value: __il::ByRefMut<f64>) -> bool;
            static fn NumberToDouble(number: __il::ByRefMut<crate::System::Number_NumberBuffer>) -> f64;
            static fn NumberToInt32(number: __il::ByRefMut<crate::System::Number_NumberBuffer>, value: __il::ByRefMut<i32>) -> bool;
            static fn NumberToInt64(number: __il::ByRefMut<crate::System::Number_NumberBuffer>, value: __il::ByRefMut<i64>) -> bool;
            static fn NumberToString(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, format: __il::Il2CppChar, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, isDecimal: bool);
            static fn NumberToStringFormat(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn NumberToUInt32(number: __il::ByRefMut<crate::System::Number_NumberBuffer>, value: __il::ByRefMut<u32>) -> bool;
            static fn NumberToUInt64(number: __il::ByRefMut<crate::System::Number_NumberBuffer>, value: __il::ByRefMut<u64>) -> bool;
            static fn ParseDecimal(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> crate::System::Decimal;
            static fn ParseDouble(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> f64;
            static fn ParseFormatSpecifier(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, digits: __il::ByRefMut<i32>) -> __il::Il2CppChar;
            static fn ParseInt32(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> i32;
            static fn ParseInt64(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> i64;
            static fn ParseNumber(str: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, strEnd: __il::Gc<__il::Il2CppObject>, styles: crate::System::Globalization::NumberStyles, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, parseDecimal: bool) -> bool;
            static fn ParseSingle(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> f32;
            static fn ParseUInt32(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> u32;
            static fn ParseUInt64(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> u64;
            static fn RoundNumber(number: __il::ByRefMut<crate::System::Number_NumberBuffer>, pos: i32);
            static fn StringToNumber(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, parseDecimal: bool);
            static fn ThrowOverflowOrFormatException(overflow: bool, overflowResourceKey: __il::Gc<__il::Il2CppString>);
            static fn TrailingZeros(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, index: i32) -> bool;
            static fn TryCopyTo(source: __il::Gc<__il::Il2CppString>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormatDecimal(value: crate::System::Decimal, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormatDouble(value: f64, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormatInt32(value: i32, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormatInt64(value: i64, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormatSingle(value: f32, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormatUInt32(value: u32, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormatUInt64(value: u64, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryInt32ToHexStr(value: i32, hexBase: __il::Il2CppChar, digits: i32, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryInt64ToHexStr(value: i64, hexBase: __il::Il2CppChar, digits: i32, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryNegativeInt32ToDecStr(value: i32, digits: i32, sNegative: __il::Gc<__il::Il2CppString>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryNegativeInt64ToDecStr(input: i64, digits: i32, sNegative: __il::Gc<__il::Il2CppString>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryParseDecimal(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<crate::System::Decimal>) -> bool;
            static fn TryParseDouble(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<f64>) -> bool;
            static fn TryParseInt32(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<i32>) -> bool;
            static fn TryParseInt32IntegerStyle(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<i32>, failureIsOverflow: __il::ByRefMut<bool>) -> bool;
            static fn TryParseInt64(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<i64>) -> bool;
            static fn TryParseInt64IntegerStyle(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<i64>, failureIsOverflow: __il::ByRefMut<bool>) -> bool;
            static fn TryParseSingle(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<f32>) -> bool;
            static fn TryParseUInt32(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<u32>) -> bool;
            static fn TryParseUInt32HexNumberStyle(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<u32>, failureIsOverflow: __il::ByRefMut<bool>) -> bool;
            static fn TryParseUInt32IntegerStyle(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<u32>, failureIsOverflow: __il::ByRefMut<bool>) -> bool;
            static fn TryParseUInt64(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<u64>) -> bool;
            static fn TryParseUInt64HexNumberStyle(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<u64>, failureIsOverflow: __il::ByRefMut<bool>) -> bool;
            static fn TryParseUInt64IntegerStyle(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<u64>, failureIsOverflow: __il::ByRefMut<bool>) -> bool;
            static fn TryStringToNumber(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, number: __il::ByRefMut<crate::System::Number_NumberBuffer>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, parseDecimal: bool) -> bool;
            static fn TryUInt32ToDecStr(value: u32, digits: i32, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryUInt64ToDecStr(value: u64, digits: i32, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn UInt32ToDecChars(bufferEnd: __il::Gc<__il::Il2CppObject>, value: u32, digits: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn UInt32ToDecStr(value: u32, digits: i32) -> __il::Gc<__il::Il2CppString>;
            static fn UInt32ToNumber(value: u32, number: __il::ByRefMut<crate::System::Number_NumberBuffer>);
            static fn UInt64ToDecStr(value: u64, digits: i32) -> __il::Gc<__il::Il2CppString>;
            static fn UInt64ToNumber(value: u64, number: __il::ByRefMut<crate::System::Number_NumberBuffer>);
            static fn abs(value: i32) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Number+NumberBuffer")]
cordl_type! {
    #[il2cpp("System", "Number/NumberBuffer", feature = "System+Number+NumberBuffer")]
    struct Number_NumberBuffer, packed = 1 {
        fields {
            pub precision: i32,
            pub scale: i32,
            pub _sign: i32,
            pub _digits: crate::System::Number_NumberBuffer_DigitsAndNullTerminator,
            pub _allDigits: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Number+NumberBuffer+DigitsAndNullTerminator")]
            pub DigitsAndNullTerminator = crate::System::Number_NumberBuffer_DigitsAndNullTerminator;
        }
        methods {
            inst fn get_digits() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_sign() -> bool;
            inst fn set_sign(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Number+NumberBuffer+DigitsAndNullTerminator")]
cordl_type! {
    #[il2cpp("System", "Number/NumberBuffer/DigitsAndNullTerminator", feature = "System+Number+NumberBuffer+DigitsAndNullTerminator")]
    struct Number_NumberBuffer_DigitsAndNullTerminator, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<102, u8>,
        }
    }
}
