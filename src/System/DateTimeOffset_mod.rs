use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DateTimeOffset")]
cordl_type! {
    #[il2cpp("System", "DateTimeOffset", feature = "System+DateTimeOffset")]
    struct DateTimeOffset {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<crate::System::DateTimeOffset>,
            crate::System::IEquatable_1<crate::System::DateTimeOffset>,
            crate::System::IFormattable,
            crate::System::ISpanFormattable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _dateTime: crate::System::DateTime,
            pub _offsetMinutes: i16,
        }
        methods {
            inst fn AddTicks(ticks: i64) -> crate::System::DateTimeOffset;
            static fn Compare(first: crate::System::DateTimeOffset, second: crate::System::DateTimeOffset) -> i32;
            inst fn CompareTo(other: crate::System::DateTimeOffset) -> i32;
            inst fn Equals_DateTimeOffset1(other: crate::System::DateTimeOffset) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn FromFileTime(fileTime: i64) -> crate::System::DateTimeOffset;
            static fn FromUnixTimeSeconds(seconds: i64) -> crate::System::DateTimeOffset;
            virtual(2) fn GetHashCode() -> i32;
            static fn ParseExact(input: __il::Gc<__il::Il2CppString>, format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::DateTimeStyles) -> crate::System::DateTimeOffset;
            static fn Parse_DateTimeStyles1(input: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::DateTimeStyles) -> crate::System::DateTimeOffset = "Parse";
            static fn Parse_Il2CppString_IFormatProvider0(input: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTimeOffset = "Parse";
            inst fn System_IComparable_CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.IComparable.CompareTo";
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn ToLocalTime_0() -> crate::System::DateTimeOffset = "ToLocalTime";
            inst fn ToLocalTime__cordl_bool1(throwOnOverflow: bool) -> crate::System::DateTimeOffset = "ToLocalTime";
            inst fn ToOffset(offset: crate::System::TimeSpan) -> crate::System::DateTimeOffset;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider1(formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToUniversalTime() -> crate::System::DateTimeOffset;
            inst fn ToUnixTimeSeconds() -> i64;
            inst fn TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> bool;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool;
            static fn TryParseExact_Il2CppArray1(input: __il::Gc<__il::Il2CppString>, formats: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, formatProvider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool = "TryParseExact";
            static fn TryParseExact_Il2CppString0(input: __il::Gc<__il::Il2CppString>, format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool = "TryParseExact";
            static fn ValidateDate(dateTime: crate::System::DateTime, offset: crate::System::TimeSpan) -> crate::System::DateTime;
            static fn ValidateOffset(offset: crate::System::TimeSpan) -> i16;
            static fn ValidateStyles(style: crate::System::Globalization::DateTimeStyles, parameterName: __il::Gc<__il::Il2CppString>) -> crate::System::Globalization::DateTimeStyles;
            inst fn _ctor_DateTime1(dateTime: crate::System::DateTime) = ".ctor";
            inst fn _ctor_DateTime_TimeSpan2(dateTime: crate::System::DateTime, offset: crate::System::TimeSpan) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext6(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_TimeSpan3(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, offset: crate::System::TimeSpan) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_i32_Calendar_TimeSpan5(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, calendar: __il::Gc<crate::System::Globalization::Calendar>, offset: crate::System::TimeSpan) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_i32_TimeSpan4(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, offset: crate::System::TimeSpan) = ".ctor";
            inst fn _ctor_i64_TimeSpan0(ticks: i64, offset: crate::System::TimeSpan) = ".ctor";
            inst fn get_ClockDateTime() -> crate::System::DateTime;
            inst fn get_DateTime() -> crate::System::DateTime;
            inst fn get_Day() -> i32;
            inst fn get_Hour() -> i32;
            inst fn get_LocalDateTime() -> crate::System::DateTime;
            inst fn get_Millisecond() -> i32;
            inst fn get_Minute() -> i32;
            inst fn get_Month() -> i32;
            static fn get_Now() -> crate::System::DateTimeOffset;
            inst fn get_Offset() -> crate::System::TimeSpan;
            inst fn get_Second() -> i32;
            inst fn get_Ticks() -> i64;
            inst fn get_TimeOfDay() -> crate::System::TimeSpan;
            inst fn get_UtcDateTime() -> crate::System::DateTime;
            static fn get_UtcNow() -> crate::System::DateTimeOffset;
            inst fn get_Year() -> i32;
            static fn op_Equality(left: crate::System::DateTimeOffset, right: crate::System::DateTimeOffset) -> bool;
            static fn op_Implicit(dateTime: crate::System::DateTime) -> crate::System::DateTimeOffset;
            static fn op_Inequality(left: crate::System::DateTimeOffset, right: crate::System::DateTimeOffset) -> bool;
            static fn op_Subtraction(left: crate::System::DateTimeOffset, right: crate::System::DateTimeOffset) -> crate::System::TimeSpan;
        }
    }
}
