use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DateTimeUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DateTimeUtils", feature = "Newtonsoft+Json+Utilities+DateTimeUtils")]
    class DateTimeUtils: __il::Il2CppObject {
        consts {
            DaysPer100Years: i32 = 36524i32;
            DaysPer400Years: i32 = 146097i32;
            DaysPer4Years: i32 = 1461i32;
            DaysPerYear: i32 = 365i32;
            IsoDateFormat: &'static str = "yyyy-MM-ddTHH:mm:ss.FFFFFFFK";
            TicksPerDay: i64 = 864000000000i64;
        }
        methods {
            static fn ConvertDateTimeToJavaScriptTicks_DateTime1(dateTime: crate::System::DateTime) -> i64 = "ConvertDateTimeToJavaScriptTicks";
            static fn ConvertDateTimeToJavaScriptTicks_TimeSpan0(dateTime: crate::System::DateTime, offset: crate::System::TimeSpan) -> i64 = "ConvertDateTimeToJavaScriptTicks";
            static fn ConvertDateTimeToJavaScriptTicks__cordl_bool2(dateTime: crate::System::DateTime, convertToUtc: bool) -> i64 = "ConvertDateTimeToJavaScriptTicks";
            static fn ConvertJavaScriptTicksToDateTime(javaScriptTicks: i64) -> crate::System::DateTime;
            static fn CopyIntToCharArray(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, value: i32, digits: i32);
            static fn CreateDateTime(dateTimeParser: crate::Newtonsoft::Json::Utilities::DateTimeParser) -> crate::System::DateTime;
            static fn EnsureDateTime(value: crate::System::DateTime, timeZone: crate::Newtonsoft::Json::DateTimeZoneHandling) -> crate::System::DateTime;
            static fn GetDateValues(td: crate::System::DateTime, year: __il::ByRefMut<i32>, month: __il::ByRefMut<i32>, day: __il::ByRefMut<i32>);
            static fn GetUtcOffset(d: crate::System::DateTime) -> crate::System::TimeSpan;
            static fn SwitchToLocalTime(value: crate::System::DateTime) -> crate::System::DateTime;
            static fn SwitchToUtcTime(value: crate::System::DateTime) -> crate::System::DateTime;
            static fn ToSerializationMode(kind: crate::System::DateTimeKind) -> crate::System::Xml::XmlDateTimeSerializationMode;
            static fn ToUniversalTicks_DateTime0(dateTime: crate::System::DateTime) -> i64 = "ToUniversalTicks";
            static fn ToUniversalTicks_TimeSpan1(dateTime: crate::System::DateTime, offset: crate::System::TimeSpan) -> i64 = "ToUniversalTicks";
            static fn TryParseDateTimeExact(text: __il::Gc<__il::Il2CppString>, dateTimeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling, dateFormatString: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, dt: __il::ByRefMut<crate::System::DateTime>) -> bool;
            static fn TryParseDateTimeIso(text: crate::Newtonsoft::Json::Utilities::StringReference, dateTimeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling, dt: __il::ByRefMut<crate::System::DateTime>) -> bool;
            static fn TryParseDateTimeMicrosoft(text: crate::Newtonsoft::Json::Utilities::StringReference, dateTimeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling, dt: __il::ByRefMut<crate::System::DateTime>) -> bool;
            static fn TryParseDateTimeOffsetExact(text: __il::Gc<__il::Il2CppString>, dateFormatString: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, dt: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool;
            static fn TryParseDateTimeOffsetIso(text: crate::Newtonsoft::Json::Utilities::StringReference, dt: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool;
            static fn TryParseDateTimeOffsetMicrosoft(text: crate::Newtonsoft::Json::Utilities::StringReference, dt: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool;
            static fn TryParseDateTimeOffset_Il2CppString1(s: __il::Gc<__il::Il2CppString>, dateFormatString: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, dt: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool = "TryParseDateTimeOffset";
            static fn TryParseDateTimeOffset_StringReference0(s: crate::Newtonsoft::Json::Utilities::StringReference, dateFormatString: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, dt: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool = "TryParseDateTimeOffset";
            static fn TryParseDateTime_Il2CppString1(s: __il::Gc<__il::Il2CppString>, dateTimeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling, dateFormatString: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, dt: __il::ByRefMut<crate::System::DateTime>) -> bool = "TryParseDateTime";
            static fn TryParseDateTime_StringReference0(s: crate::Newtonsoft::Json::Utilities::StringReference, dateTimeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling, dateFormatString: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, dt: __il::ByRefMut<crate::System::DateTime>) -> bool = "TryParseDateTime";
            static fn TryParseMicrosoftDate(text: crate::Newtonsoft::Json::Utilities::StringReference, ticks: __il::ByRefMut<i64>, offset: __il::ByRefMut<crate::System::TimeSpan>, kind: __il::ByRefMut<crate::System::DateTimeKind>) -> bool;
            static fn TryReadOffset(offsetText: crate::Newtonsoft::Json::Utilities::StringReference, startIndex: i32, offset: __il::ByRefMut<crate::System::TimeSpan>) -> bool;
            static fn UniversalTicksToJavaScriptTicks(universalTicks: i64) -> i64;
            static fn WriteDateTimeOffset(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, offset: crate::System::TimeSpan, format: crate::Newtonsoft::Json::DateFormatHandling) -> i32;
            static fn WriteDateTimeOffsetString(writer: __il::Gc<crate::System::IO::TextWriter>, value: crate::System::DateTimeOffset, format: crate::Newtonsoft::Json::DateFormatHandling, formatString: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            static fn WriteDateTimeString_Il2CppArray_i32_DateTime_Nullable_1_DateTimeKind_DateFormatHandling1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, value: crate::System::DateTime, offset: crate::System::Nullable_1<crate::System::TimeSpan>, kind: crate::System::DateTimeKind, format: crate::Newtonsoft::Json::DateFormatHandling) -> i32 = "WriteDateTimeString";
            static fn WriteDateTimeString_TextWriter_DateTime_DateFormatHandling_Il2CppString_CultureInfo0(writer: __il::Gc<crate::System::IO::TextWriter>, value: crate::System::DateTime, format: crate::Newtonsoft::Json::DateFormatHandling, formatString: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) = "WriteDateTimeString";
            static fn WriteDefaultIsoDate(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, dt: crate::System::DateTime) -> i32;
        }
    }
}
