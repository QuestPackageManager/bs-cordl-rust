use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+TaiwanCalendar")]
cordl_type! {
    #[il2cpp("System.Globalization", "TaiwanCalendar", feature = "System+Globalization+TaiwanCalendar")]
    class TaiwanCalendar: crate::System::Globalization::Calendar {
        fields {
            pub helper: __il::Gc<crate::System::Globalization::GregorianCalendarHelper>,
        }
        methods {
            virtual(11) fn GetDayOfMonth(_cordl_time: crate::System::DateTime) -> i32;
            virtual(12) fn GetDayOfWeek(_cordl_time: crate::System::DateTime) -> crate::System::DayOfWeek;
            virtual(13) fn GetDaysInMonth(year: i32, month: i32, era: i32) -> i32;
            virtual(14) fn GetDaysInYear(year: i32, era: i32) -> i32;
            static fn GetDefaultInstance() -> __il::Gc<crate::System::Globalization::Calendar>;
            virtual(15) fn GetEra(_cordl_time: crate::System::DateTime) -> i32;
            virtual(17) fn GetMonth(_cordl_time: crate::System::DateTime) -> i32;
            virtual(18) fn GetMonthsInYear(year: i32, era: i32) -> i32;
            virtual(19) fn GetYear(_cordl_time: crate::System::DateTime) -> i32;
            virtual(21) fn IsLeapYear(year: i32, era: i32) -> bool;
            ctor fn New();
            virtual(23) fn ToDateTime(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, era: i32) -> crate::System::DateTime;
            virtual(30) fn ToFourDigitYear(year: i32) -> i32;
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_Eras() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(7) fn get_ID() -> i32;
            virtual(6) fn get_MaxSupportedDateTime() -> crate::System::DateTime;
            virtual(5) fn get_MinSupportedDateTime() -> crate::System::DateTime;
            virtual(28) fn get_TwoDigitYearMax() -> i32;
            virtual(29) fn set_TwoDigitYearMax(value: i32);
        }
    }
}
