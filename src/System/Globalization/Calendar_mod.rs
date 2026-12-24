use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+Calendar")]
cordl_type! {
    #[il2cpp("System.Globalization", "Calendar", feature = "System+Globalization+Calendar")]
    class Calendar: __il::Il2CppObject, contract = Calendar_Methods {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub m_currentEraValue: i32,
            pub m_isReadOnly: bool,
            pub twoDigitYearMax: i32,
        }
        methods {
            virtual(9) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            abstract(11) fn GetDayOfMonth(_cordl_time: crate::System::DateTime) -> i32;
            abstract(12) fn GetDayOfWeek(_cordl_time: crate::System::DateTime) -> crate::System::DayOfWeek;
            abstract(13) fn GetDaysInMonth(year: i32, month: i32, era: i32) -> i32;
            abstract(14) fn GetDaysInYear(year: i32, era: i32) -> i32;
            abstract(15) fn GetEra(_cordl_time: crate::System::DateTime) -> i32;
            abstract(17) fn GetMonth(_cordl_time: crate::System::DateTime) -> i32;
            abstract(18) fn GetMonthsInYear(year: i32, era: i32) -> i32;
            static fn GetSystemTwoDigitYearSetting(CalID: i32, defaultYearValue: i32) -> i32;
            abstract(19) fn GetYear(_cordl_time: crate::System::DateTime) -> i32;
            virtual(20) fn IsLeapYear_i32_0(year: i32) -> bool = "IsLeapYear";
            abstract(21) fn IsLeapYear_i32_1(year: i32, era: i32) -> bool = "IsLeapYear";
            virtual(27) fn IsValidDay(year: i32, month: i32, day: i32, era: i32) -> bool;
            virtual(26) fn IsValidMonth(year: i32, month: i32, era: i32) -> bool;
            virtual(25) fn IsValidYear(year: i32, era: i32) -> bool;
            ctor fn New();
            inst fn SetReadOnlyState(readOnly: bool);
            static fn TimeToTicks(hour: i32, minute: i32, second: i32, millisecond: i32) -> i64;
            abstract(23) fn ToDateTime_i32_1(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, era: i32) -> crate::System::DateTime = "ToDateTime";
            virtual(22) fn ToDateTime_i32_i32_i32_i32_i32_i32_i32_0(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32) -> crate::System::DateTime = "ToDateTime";
            virtual(30) fn ToFourDigitYear(year: i32) -> i32;
            virtual(24) fn TryToDateTime(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, millisecond: i32, era: i32, result: __il::ByRefMut<crate::System::DateTime>) -> bool;
            inst fn VerifyWritable();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_BaseCalendarID() -> i32;
            virtual(10) fn get_CurrentEraValue() -> i32;
            abstract(16) fn get_Eras() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(7) fn get_ID() -> i32;
            virtual(6) fn get_MaxSupportedDateTime() -> crate::System::DateTime;
            virtual(5) fn get_MinSupportedDateTime() -> crate::System::DateTime;
            virtual(28) fn get_TwoDigitYearMax() -> i32;
            virtual(29) fn set_TwoDigitYearMax(value: i32);
        }
    }
}
