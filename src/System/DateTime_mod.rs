use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DateTime")]
cordl_type! {
    #[il2cpp("System", "DateTime", feature = "System+DateTime")]
    struct DateTime {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<crate::System::DateTime>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<crate::System::DateTime>,
            crate::System::IFormattable,
            crate::System::ISpanFormattable,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _dateData: u64,
        }
        consts {
            DateDataField: &'static str = "dateData";
            DatePartDay: i32 = 3i32;
            DatePartDayOfYear: i32 = 1i32;
            DatePartMonth: i32 = 2i32;
            DatePartYear: i32 = 0i32;
            DaysPer100Years: i32 = 36524i32;
            DaysPer400Years: i32 = 146097i32;
            DaysPer4Years: i32 = 1461i32;
            DaysPerYear: i32 = 365i32;
            DaysTo10000: i32 = 3652059i32;
            DaysTo1601: i32 = 584388i32;
            DaysTo1899: i32 = 693593i32;
            DaysTo1970: i32 = 719162i32;
            DoubleDateOffset: i64 = 599264352000000000i64;
            FileTimeOffset: i64 = 504911232000000000i64;
            FlagsMask: u64 = 13835058055282163712u64;
            KindLocal: u64 = 9223372036854775808u64;
            KindLocalAmbiguousDst: u64 = 13835058055282163712u64;
            KindShift: i32 = 62i32;
            KindUnspecified: u64 = 0u64;
            KindUtc: u64 = 4611686018427387904u64;
            LocalMask: u64 = 9223372036854775808u64;
            MaxMillis: i64 = 315537897600000i64;
            MaxTicks: i64 = 3155378975999999999i64;
            MillisPerDay: i32 = 86400000i32;
            MillisPerHour: i32 = 3600000i32;
            MillisPerMinute: i32 = 60000i32;
            MillisPerSecond: i32 = 1000i32;
            MinTicks: i64 = 0i64;
            OADateMaxAsDouble: f64 = 2958466f64;
            OADateMinAsDouble: f64 = -657435f64;
            OADateMinAsTicks: i64 = 31241376000000000i64;
            TicksCeiling: i64 = 4611686018427387904i64;
            TicksField: &'static str = "ticks";
            TicksMask: u64 = 4611686018427387903u64;
            TicksPerDay: i64 = 864000000000i64;
            TicksPerHour: i64 = 36000000000i64;
            TicksPerMillisecond: i64 = 10000i64;
            TicksPerMinute: i64 = 600000000i64;
            TicksPerSecond: i64 = 10000000i64;
            UnixEpochTicks: i64 = 621355968000000000i64;
        }
        methods {
            inst fn AddDays(value: f64) -> crate::System::DateTime;
            inst fn AddMilliseconds(value: f64) -> crate::System::DateTime;
            inst fn AddMinutes(value: f64) -> crate::System::DateTime;
            inst fn AddMonths(months: i32) -> crate::System::DateTime;
            inst fn AddSeconds(value: f64) -> crate::System::DateTime;
            inst fn AddTicks(value: i64) -> crate::System::DateTime;
            inst fn AddYears(value: i32) -> crate::System::DateTime;
            inst fn Add_TimeSpan0(value: crate::System::TimeSpan) -> crate::System::DateTime = "Add";
            inst fn Add_f64_i32_1(value: f64, scale: i32) -> crate::System::DateTime = "Add";
            static fn Compare(t1: crate::System::DateTime, t2: crate::System::DateTime) -> i32;
            inst fn CompareTo_DateTime1(value: crate::System::DateTime) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            static fn DateToTicks(year: i32, month: i32, day: i32) -> i64;
            static fn DaysInMonth(year: i32, month: i32) -> i32;
            inst fn Equals_DateTime1(value: crate::System::DateTime) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn FromBinary(dateData: i64) -> crate::System::DateTime;
            static fn FromBinaryRaw(dateData: i64) -> crate::System::DateTime;
            static fn FromFileTime(fileTime: i64) -> crate::System::DateTime;
            static fn FromFileTimeUtc(fileTime: i64) -> crate::System::DateTime;
            inst fn GetDatePart_ByRefMut_ByRefMut_ByRefMut1(year: __il::ByRefMut<i32>, month: __il::ByRefMut<i32>, day: __il::ByRefMut<i32>) = "GetDatePart";
            inst fn GetDatePart_i32_0(part: i32) -> i32 = "GetDatePart";
            virtual(2) fn GetHashCode() -> i32;
            static fn GetSystemTimeAsFileTime() -> i64;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            inst fn IsAmbiguousDaylightSavingTime() -> bool;
            static fn IsLeapYear(year: i32) -> bool;
            static fn ParseExact_Il2CppArray_DateTimeStyles2(s: __il::Gc<__il::Il2CppString>, formats: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, provider: __il::Gc<crate::System::IFormatProvider>, style: crate::System::Globalization::DateTimeStyles) -> crate::System::DateTime = "ParseExact";
            static fn ParseExact_Il2CppString0(s: __il::Gc<__il::Il2CppString>, format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTime = "ParseExact";
            static fn ParseExact_Il2CppString_DateTimeStyles1(s: __il::Gc<__il::Il2CppString>, format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, style: crate::System::Globalization::DateTimeStyles) -> crate::System::DateTime = "ParseExact";
            static fn Parse_IFormatProvider1(s: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTime = "Parse";
            static fn Parse_IFormatProvider_DateTimeStyles2(s: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::DateTimeStyles) -> crate::System::DateTime = "Parse";
            static fn Parse_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime = "Parse";
            static fn SpecifyKind(value: crate::System::DateTime, kind: crate::System::DateTimeKind) -> crate::System::DateTime;
            inst fn Subtract(value: crate::System::DateTime) -> crate::System::TimeSpan;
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
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            static fn TimeToTicks(hour: i32, minute: i32, second: i32) -> i64;
            inst fn ToBinaryRaw() -> i64;
            inst fn ToLocalTime_0() -> crate::System::DateTime = "ToLocalTime";
            inst fn ToLocalTime__cordl_bool1(throwOnOverflow: bool) -> crate::System::DateTime = "ToLocalTime";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider2(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider3(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToUniversalTime() -> crate::System::DateTime;
            static fn TryCreate(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, result: __il::ByRefMut<crate::System::DateTime>) -> bool;
            inst fn TryFormat(destination: crate::System::Span_1<char>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<char>, provider: __il::Gc<crate::System::IFormatProvider>) -> bool;
            static fn TryParse(s: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTime>) -> bool;
            static fn TryParseExact(s: __il::Gc<__il::Il2CppString>, format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>, style: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTime>) -> bool;
            inst fn _ctor_SerializationInfo_StreamingContext10(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_i32_i32_4(year: i32, month: i32, day: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_5(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_DateTimeKind6(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, kind: crate::System::DateTimeKind) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_i32_7(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_i32_Calendar9(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, calendar: __il::Gc<crate::System::Globalization::Calendar>) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_i32_DateTimeKind8(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, kind: crate::System::DateTimeKind) = ".ctor";
            inst fn _ctor_i64_0(ticks: i64) = ".ctor";
            inst fn _ctor_i64_DateTimeKind2(ticks: i64, kind: crate::System::DateTimeKind) = ".ctor";
            inst fn _ctor_i64_DateTimeKind__cordl_bool3(ticks: i64, kind: crate::System::DateTimeKind, isAmbiguousDst: bool) = ".ctor";
            inst fn _ctor_u64_1(dateData: u64) = ".ctor";
            inst fn get_Date() -> crate::System::DateTime;
            inst fn get_Day() -> i32;
            inst fn get_DayOfWeek() -> crate::System::DayOfWeek;
            inst fn get_Hour() -> i32;
            inst fn get_InternalKind() -> u64;
            inst fn get_InternalTicks() -> i64;
            inst fn get_Kind() -> crate::System::DateTimeKind;
            inst fn get_Millisecond() -> i32;
            inst fn get_Minute() -> i32;
            inst fn get_Month() -> i32;
            static fn get_Now() -> crate::System::DateTime;
            inst fn get_Second() -> i32;
            inst fn get_Ticks() -> i64;
            inst fn get_TimeOfDay() -> crate::System::TimeSpan;
            static fn get_UtcNow() -> crate::System::DateTime;
            inst fn get_Year() -> i32;
            static fn op_Addition(d: crate::System::DateTime, t: crate::System::TimeSpan) -> crate::System::DateTime;
            static fn op_Equality(d1: crate::System::DateTime, d2: crate::System::DateTime) -> bool;
            static fn op_GreaterThan(t1: crate::System::DateTime, t2: crate::System::DateTime) -> bool;
            static fn op_GreaterThanOrEqual(t1: crate::System::DateTime, t2: crate::System::DateTime) -> bool;
            static fn op_Inequality(d1: crate::System::DateTime, d2: crate::System::DateTime) -> bool;
            static fn op_LessThan(t1: crate::System::DateTime, t2: crate::System::DateTime) -> bool;
            static fn op_LessThanOrEqual(t1: crate::System::DateTime, t2: crate::System::DateTime) -> bool;
            static fn op_Subtraction_DateTime1(d1: crate::System::DateTime, d2: crate::System::DateTime) -> crate::System::TimeSpan = "op_Subtraction";
            static fn op_Subtraction_TimeSpan0(d: crate::System::DateTime, t: crate::System::TimeSpan) -> crate::System::DateTime = "op_Subtraction";
        }
    }
}
