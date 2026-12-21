use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+GregorianCalendarHelper")]
cordl_type! {
    #[il2cpp("System.Globalization", "GregorianCalendarHelper", feature = "System+Globalization+GregorianCalendarHelper")]
    class GregorianCalendarHelper: __il::Il2CppObject {
        fields {
            pub m_maxYear: i32,
            pub m_minYear: i32,
            pub m_Cal: __il::Gc<crate::System::Globalization::Calendar>,
            pub m_EraInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::EraInfo>>>,
            pub m_eras: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_minDate: crate::System::DateTime,
        }
        methods {
            inst fn CheckTicksRange(ticks: i64);
            static fn DateToTicks(year: i32, month: i32, day: i32) -> i64;
            static fn GetAbsoluteDate(year: i32, month: i32, day: i32) -> i64;
            virtual(4) fn GetDatePart(ticks: i64, part: i32) -> i32;
            inst fn GetDayOfMonth(_cordl_time: crate::System::DateTime) -> i32;
            inst fn GetDayOfWeek(_cordl_time: crate::System::DateTime) -> crate::System::DayOfWeek;
            inst fn GetDaysInMonth(year: i32, month: i32, era: i32) -> i32;
            inst fn GetDaysInYear(year: i32, era: i32) -> i32;
            inst fn GetEra(_cordl_time: crate::System::DateTime) -> i32;
            inst fn GetGregorianYear(year: i32, era: i32) -> i32;
            inst fn GetMonth(_cordl_time: crate::System::DateTime) -> i32;
            inst fn GetMonthsInYear(year: i32, era: i32) -> i32;
            inst fn GetYear(_cordl_time: crate::System::DateTime) -> i32;
            inst fn GetYearOffset(year: i32, era: i32, throwOnError: bool) -> i32;
            inst fn IsLeapYear(year: i32, era: i32) -> bool;
            inst fn IsValidYear(year: i32, era: i32) -> bool;
            ctor fn New(cal: __il::Gc<crate::System::Globalization::Calendar>, eraInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::EraInfo>>>);
            static fn TimeToTicks(hour: i32, minute: i32, second: i32, millisecond: i32) -> i64;
            inst fn ToDateTime(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, era: i32) -> crate::System::DateTime;
            inst fn ToFourDigitYear(year: i32, twoDigitYearMax: i32) -> i32;
            inst fn _ctor(cal: __il::Gc<crate::System::Globalization::Calendar>, eraInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::EraInfo>>>) = ".ctor";
            inst fn get_Eras() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_MaxYear() -> i32;
        }
    }
}
