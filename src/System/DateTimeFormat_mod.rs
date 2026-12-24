use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DateTimeFormat")]
cordl_type! {
    #[il2cpp("System", "DateTimeFormat", feature = "System+DateTimeFormat")]
    class DateTimeFormat: __il::Il2CppObject {
        methods {
            static fn Append2DigitNumber(result: __il::Gc<crate::System::Text::StringBuilder>, val: i32);
            static fn ExpandPredefinedFormat(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dateTime: __il::ByRefMut<crate::System::DateTime>, dtfi: __il::ByRefMut<__il::Gc<crate::System::Globalization::DateTimeFormatInfo>>, offset: __il::ByRefMut<crate::System::TimeSpan>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatCustomized(dateTime: crate::System::DateTime, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, offset: crate::System::TimeSpan, result: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Text::StringBuilder>;
            static fn FormatCustomizedRoundripTimeZone(dateTime: crate::System::DateTime, offset: crate::System::TimeSpan, result: __il::Gc<crate::System::Text::StringBuilder>);
            static fn FormatCustomizedTimeZone(dateTime: crate::System::DateTime, offset: crate::System::TimeSpan, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, tokenLen: i32, timeOnly: bool, result: __il::Gc<crate::System::Text::StringBuilder>);
            static fn FormatDayOfWeek(dayOfWeek: i32, repeat: i32, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatDigits_StringBuilder_i32_i32_0(outputBuffer: __il::Gc<crate::System::Text::StringBuilder>, value: i32, len: i32) = "FormatDigits";
            static fn FormatDigits__cordl_bool1(outputBuffer: __il::Gc<crate::System::Text::StringBuilder>, value: i32, len: i32, overrideLengthLimit: bool) = "FormatDigits";
            static fn FormatHebrewMonthName(_cordl_time: crate::System::DateTime, month: i32, repeatCount: i32, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatMonth(month: i32, repeatCount: i32, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatStringBuilder(dateTime: crate::System::DateTime, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, offset: crate::System::TimeSpan) -> __il::Gc<crate::System::Text::StringBuilder>;
            static fn Format_DateTime_Il2CppString_IFormatProvider0(dateTime: crate::System::DateTime, format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_TimeSpan1(dateTime: crate::System::DateTime, format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, offset: crate::System::TimeSpan) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn GetRealFormat(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn HebrewFormatDigits(outputBuffer: __il::Gc<crate::System::Text::StringBuilder>, digits: i32);
            static fn InvalidFormatForLocal(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dateTime: crate::System::DateTime);
            static fn IsUseGenitiveForm(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, index: i32, tokenLen: i32, patternToMatch: __il::Il2CppChar) -> bool;
            static fn ParseNextChar(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, pos: i32) -> i32;
            static fn ParseQuoteString(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, pos: i32, result: __il::Gc<crate::System::Text::StringBuilder>) -> i32;
            static fn ParseRepeatPattern(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, pos: i32, patternChar: __il::Il2CppChar) -> i32;
            static fn TryFormatO(dateTime: crate::System::DateTime, offset: crate::System::TimeSpan, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormatR(dateTime: crate::System::DateTime, offset: crate::System::TimeSpan, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            static fn TryFormat_DateTime_Span_1_ByRefMut_ReadOnlySpan_1_IFormatProvider0(dateTime: crate::System::DateTime, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> bool = "TryFormat";
            static fn TryFormat_TimeSpan1(dateTime: crate::System::DateTime, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>, offset: crate::System::TimeSpan) -> bool = "TryFormat";
            static fn WriteDigits(value: u64, buffer: crate::System::Span_1<__il::Il2CppChar>);
            static fn WriteFourDecimalDigits(value: u32, buffer: crate::System::Span_1<__il::Il2CppChar>, startingIndex: i32);
            static fn WriteTwoDecimalDigits(value: u32, destination: crate::System::Span_1<__il::Il2CppChar>, offset: i32);
        }
    }
}
