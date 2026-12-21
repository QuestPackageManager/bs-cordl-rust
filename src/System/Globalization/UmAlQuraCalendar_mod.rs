use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+UmAlQuraCalendar")]
cordl_type! {
    #[il2cpp("System.Globalization", "UmAlQuraCalendar", feature = "System+Globalization+UmAlQuraCalendar")]
    class UmAlQuraCalendar: crate::System::Globalization::Calendar {
        types {
            #[cfg(feature = "System+Globalization+UmAlQuraCalendar+DateMapping")]
            pub DateMapping = crate::System::Globalization::UmAlQuraCalendar_DateMapping;
        }
        methods {
            static fn CheckEraRange(era: i32);
            static fn CheckTicksRange(ticks: i64);
            static fn CheckYearMonthRange(year: i32, month: i32, era: i32);
            static fn CheckYearRange(year: i32, era: i32);
            static fn ConvertGregorianToHijri(_cordl_time: crate::System::DateTime, HijriYear: __il::ByRefMut<i32>, HijriMonth: __il::ByRefMut<i32>, HijriDay: __il::ByRefMut<i32>);
            static fn ConvertHijriToGregorian(HijriYear: i32, HijriMonth: i32, HijriDay: i32, yg: __il::ByRefMut<i32>, mg: __il::ByRefMut<i32>, dg: __il::ByRefMut<i32>);
            static fn GetAbsoluteDateUmAlQura(year: i32, month: i32, day: i32) -> i64;
            virtual(31) fn GetDatePart(_cordl_time: crate::System::DateTime, part: i32) -> i32;
            virtual(11) fn GetDayOfMonth(_cordl_time: crate::System::DateTime) -> i32;
            virtual(12) fn GetDayOfWeek(_cordl_time: crate::System::DateTime) -> crate::System::DayOfWeek;
            virtual(13) fn GetDaysInMonth(year: i32, month: i32, era: i32) -> i32;
            virtual(14) fn GetDaysInYear(year: i32, era: i32) -> i32;
            virtual(15) fn GetEra(_cordl_time: crate::System::DateTime) -> i32;
            virtual(17) fn GetMonth(_cordl_time: crate::System::DateTime) -> i32;
            virtual(18) fn GetMonthsInYear(year: i32, era: i32) -> i32;
            virtual(19) fn GetYear(_cordl_time: crate::System::DateTime) -> i32;
            static fn InitDateMapping() -> __il::Gc<__il::Il2CppArray<crate::System::Globalization::UmAlQuraCalendar_DateMapping>>;
            virtual(21) fn IsLeapYear(year: i32, era: i32) -> bool;
            ctor fn New();
            static fn RealGetDaysInYear(year: i32) -> i32;
            virtual(23) fn ToDateTime(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, era: i32) -> crate::System::DateTime;
            virtual(30) fn ToFourDigitYear(year: i32) -> i32;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_BaseCalendarID() -> i32;
            virtual(16) fn get_Eras() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(7) fn get_ID() -> i32;
            virtual(6) fn get_MaxSupportedDateTime() -> crate::System::DateTime;
            virtual(5) fn get_MinSupportedDateTime() -> crate::System::DateTime;
            virtual(28) fn get_TwoDigitYearMax() -> i32;
            virtual(29) fn set_TwoDigitYearMax(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+UmAlQuraCalendar+DateMapping")]
cordl_type! {
    #[il2cpp("System.Globalization", "UmAlQuraCalendar/DateMapping", feature = "System+Globalization+UmAlQuraCalendar+DateMapping")]
    struct UmAlQuraCalendar_DateMapping {
        fields {
            pub HijriMonthsLengthFlags: i32,
            pub GregorianDate: crate::System::DateTime,
        }
        methods {
            inst fn _ctor(MonthsLengthFlags: i32, GYear: i32, GMonth: i32, GDay: i32) = ".ctor";
        }
    }
}
