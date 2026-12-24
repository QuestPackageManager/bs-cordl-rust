use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+FormatProvider")]
cordl_type! {
    #[il2cpp("System.Globalization", "FormatProvider", feature = "System+Globalization+FormatProvider")]
    class FormatProvider: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Globalization+FormatProvider+Number")]
            pub Number = crate::System::Globalization::FormatProvider_Number;
        }
        methods {
            static fn FormatBigInteger(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, precision: i32, scale: i32, sign: bool, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, numberFormatInfo: __il::Gc<crate::System::Globalization::NumberFormatInfo>, digits: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32);
            static fn TryStringToBigInteger(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::NumberStyles, numberFormatInfo: __il::Gc<crate::System::Globalization::NumberFormatInfo>, receiver: __il::Gc<crate::System::Text::StringBuilder>, precision: __il::ByRefMut<i32>, scale: __il::ByRefMut<i32>, sign: __il::ByRefMut<bool>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+FormatProvider+Number")]
cordl_type! {
    #[il2cpp("System.Globalization", "FormatProvider/Number", feature = "System+Globalization+FormatProvider+Number")]
    class FormatProvider_Number: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Globalization+FormatProvider+Number+NumberBuffer")]
            pub NumberBuffer = crate::System::Globalization::FormatProvider_Number_NumberBuffer;
        }
        methods {
            static fn FindSection(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, section: i32) -> i32;
            static fn FormatCurrency(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn FormatExponent(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, value: i32, expChar: __il::Il2CppChar, minDigits: i32, positiveSign: bool);
            static fn FormatFixed(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, groupDigits: __il::Gc<__il::Il2CppArray<i32>>, sDecimal: __il::Gc<__il::Il2CppString>, sGroup: __il::Gc<__il::Il2CppString>);
            static fn FormatGeneral(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, expChar: __il::Il2CppChar, bSuppressScientific: bool);
            static fn FormatNumber(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn FormatPercent(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn FormatScientific(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, nMinDigits: i32, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, expChar: __il::Il2CppChar);
            static fn Int32ToDecChars(buffer: __il::Gc<__il::Il2CppObject>, index: __il::ByRefMut<i32>, value: u32, digits: i32);
            static fn IsWhite(ch: __il::Il2CppChar) -> bool;
            static fn MatchChars_Il2CppObject1(p: __il::Gc<__il::Il2CppObject>, pEnd: __il::Gc<__il::Il2CppObject>, str: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "MatchChars";
            static fn MatchChars_Il2CppString0(p: __il::Gc<__il::Il2CppObject>, pEnd: __il::Gc<__il::Il2CppObject>, str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "MatchChars";
            static fn NumberToString(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, format: __il::Il2CppChar, nMaxDigits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, isDecimal: bool);
            static fn NumberToStringFormat(sb: __il::ByRefMut<crate::System::Text::ValueStringBuilder>, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn ParseFormatSpecifier(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, digits: __il::ByRefMut<i32>) -> __il::Il2CppChar;
            static fn ParseNumber(str: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, strEnd: __il::Gc<__il::Il2CppObject>, options: crate::System::Globalization::NumberStyles, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, sb: __il::Gc<crate::System::Text::StringBuilder>, numfmt: __il::Gc<crate::System::Globalization::NumberFormatInfo>, parseDecimal: bool) -> bool;
            static fn RoundNumber(number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, pos: i32);
            static fn TrailingZeros(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, index: i32) -> bool;
            static fn TryStringToNumber(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: crate::System::Globalization::NumberStyles, number: __il::ByRefMut<crate::System::Globalization::FormatProvider_Number_NumberBuffer>, sb: __il::Gc<crate::System::Text::StringBuilder>, numfmt: __il::Gc<crate::System::Globalization::NumberFormatInfo>, parseDecimal: bool) -> bool;
            static fn wcslen(s: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+FormatProvider+Number+NumberBuffer")]
cordl_type! {
    #[il2cpp("System.Globalization", "FormatProvider/Number/NumberBuffer", feature = "System+Globalization+FormatProvider+Number+NumberBuffer")]
    struct FormatProvider_Number_NumberBuffer {
        fields {
            pub precision: i32,
            pub scale: i32,
            pub sign: bool,
            pub overrideDigits: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn get_digits() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
