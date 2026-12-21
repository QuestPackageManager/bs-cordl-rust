use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CultureData")]
cordl_type! {
    #[il2cpp("System.Globalization", "CultureData", feature = "System+Globalization+CultureData")]
    class CultureData: __il::Il2CppObject {
        fields {
            pub sAM1159: __il::Gc<__il::Il2CppString>,
            pub sPM2359: __il::Gc<__il::Il2CppString>,
            pub sTimeSeparator: __il::Gc<__il::Il2CppString>,
            pub saLongTimes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub saShortTimes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub iFirstDayOfWeek: i32,
            pub iFirstWeekOfYear: i32,
            pub waCalendars: __il::Gc<__il::Il2CppArray<i32>>,
            pub calendars: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::CalendarData>>>,
            pub sISO639Language: __il::Gc<__il::Il2CppString>,
            pub sRealName: __il::Gc<__il::Il2CppString>,
            pub bUseOverrides: bool,
            pub calendarId: i32,
            pub numberIndex: i32,
            pub iDefaultAnsiCodePage: i32,
            pub iDefaultOemCodePage: i32,
            pub iDefaultMacCodePage: i32,
            pub iDefaultEbcdicCodePage: i32,
            pub isRightToLeft: bool,
            pub sListSeparator: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Globalization+CultureData+NumberFormatEntryManaged")]
            pub NumberFormatEntryManaged = crate::System::Globalization::CultureData_NumberFormatEntryManaged;
        }
        methods {
            inst fn AbbrevEraNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn AbbreviatedDayNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn AbbreviatedEnglishEraNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn AbbreviatedGenitiveMonthNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn AbbreviatedMonthNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn DateSeparator(calendarId: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn DayNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn EraNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GenitiveMonthNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetCalendar(calendarId: i32) -> __il::Gc<crate::System::Globalization::CalendarData>;
            inst fn GetCalendarIds() -> __il::Gc<__il::Il2CppArray<crate::System::Globalization::CalendarId>>;
            static fn GetCultureData_Il2CppString__cordl_bool0(cultureName: __il::Gc<__il::Il2CppString>, useUserOverride: bool) -> __il::Gc<crate::System::Globalization::CultureData> = "GetCultureData";
            static fn GetCultureData_i32_i32_i32_Il2CppString_i32_i32_i32_i32__cordl_bool_Il2CppString1(cultureName: __il::Gc<__il::Il2CppString>, useUserOverride: bool, datetimeIndex: i32, calendarId: i32, numberIndex: i32, iso2lang: __il::Gc<__il::Il2CppString>, ansiCodePage: i32, oemCodePage: i32, macCodePage: i32, ebcdicCodePage: i32, rightToLeft: bool, listSeparator: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Globalization::CultureData> = "GetCultureData";
            static fn GetDateSeparator(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetNFIValues(nfi: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
            static fn GetSeparator(format: __il::Gc<__il::Il2CppString>, timeParts: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn IndexOfTimePart(format: __il::Gc<__il::Il2CppString>, startIndex: i32, timeParts: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn LeapYearMonthNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn LongDates(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn MonthDay(calendarId: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn MonthNames(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            static fn ReescapeWin32String(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ReescapeWin32Strings(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn ShortDates(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn UnescapeNlsString(str: __il::Gc<__il::Il2CppString>, start: i32, end: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn YearMonths(calendarId: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn create_group_sizes_array(gs0: i32, gs1: i32) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn fill_culture_data(datetimeIndex: i32);
            static fn fill_number_data(index: i32, nfe: __il::ByRefMut<crate::System::Globalization::CultureData_NumberFormatEntryManaged>) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_CalendarIds() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_CultureName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IFIRSTDAYOFWEEK() -> i32;
            inst fn get_IFIRSTWEEKOFYEAR() -> i32;
            static fn get_Invariant() -> __il::Gc<crate::System::Globalization::CultureData>;
            inst fn get_IsInvariantCulture() -> bool;
            inst fn get_LongTimes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_SAM1159() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SCOMPAREINFO() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SISO639LANGNAME() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SPM2359() -> __il::Gc<__il::Il2CppString>;
            inst fn get_STEXTINFO() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ShortTimes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_TimeSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_UseUserOverride() -> bool;
            static fn idx2string(data: __il::Gc<__il::Il2CppObject>, idx: i32) -> __il::Gc<__il::Il2CppString>;
            static fn strlen(s: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+CultureData+NumberFormatEntryManaged")]
cordl_type! {
    #[il2cpp("System.Globalization", "CultureData/NumberFormatEntryManaged", feature = "System+Globalization+CultureData+NumberFormatEntryManaged")]
    struct CultureData_NumberFormatEntryManaged {
        fields {
            pub currency_decimal_digits: i32,
            pub currency_decimal_separator: i32,
            pub currency_group_separator: i32,
            pub currency_group_sizes0: i32,
            pub currency_group_sizes1: i32,
            pub currency_negative_pattern: i32,
            pub currency_positive_pattern: i32,
            pub currency_symbol: i32,
            pub nan_symbol: i32,
            pub negative_infinity_symbol: i32,
            pub negative_sign: i32,
            pub number_decimal_digits: i32,
            pub number_decimal_separator: i32,
            pub number_group_separator: i32,
            pub number_group_sizes0: i32,
            pub number_group_sizes1: i32,
            pub number_negative_pattern: i32,
            pub per_mille_symbol: i32,
            pub percent_negative_pattern: i32,
            pub percent_positive_pattern: i32,
            pub percent_symbol: i32,
            pub positive_infinity_symbol: i32,
            pub positive_sign: i32,
        }
    }
}
