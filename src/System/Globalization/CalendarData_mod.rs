use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CalendarData")]
cordl_type! {
    #[il2cpp("System.Globalization", "CalendarData", feature = "System+Globalization+CalendarData")]
    class CalendarData: __il::Il2CppObject {
        fields {
            pub sNativeName: __il::Gc<__il::Il2CppString>,
            pub saShortDates: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saYearMonths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saLongDates: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub sMonthDay: __il::Gc<__il::Il2CppString>,
            pub saEraNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saAbbrevEraNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saAbbrevEnglishEraNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saDayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saAbbrevDayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saSuperShortDayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saAbbrevMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saMonthGenitiveNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saAbbrevMonthGenitiveNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saLeapYearMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub iTwoDigitYearMax: i32,
            pub iCurrentEra: i32,
            pub bUseUserOverrides: bool,
        }
        consts {
            MAX_CALENDARS: i32 = 23i32;
        }
        methods {
            static fn CalendarIdToCultureName(calendarId: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetCalendarData(calendarId: i32) -> __il::Gc<crate::System::Globalization::CalendarData>;
            static fn GetJapaneseEnglishEraNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetJapaneseEraNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn InitializeAbbreviatedEraNames(localeName: __il::Gc<__il::Il2CppString>, calendarId: i32);
            inst fn InitializeEraNames(localeName: __il::Gc<__il::Il2CppString>, calendarId: i32);
            ctor fn New_0();
            ctor fn New_Il2CppString_i32__cordl_bool1(localeName: __il::Gc<__il::Il2CppString>, calendarId: i32, bUseUserOverrides: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32__cordl_bool1(localeName: __il::Gc<__il::Il2CppString>, calendarId: i32, bUseUserOverrides: bool) = ".ctor";
            inst fn fill_calendar_data(localeName: __il::Gc<__il::Il2CppString>, datetimeIndex: i32) -> bool;
            static fn nativeGetCalendarData(data: __il::Gc<crate::System::Globalization::CalendarData>, localeName: __il::Gc<__il::Il2CppString>, calendarId: i32) -> bool;
            static fn nativeGetTwoDigitYearMax(calID: i32) -> i32;
        }
    }
}
