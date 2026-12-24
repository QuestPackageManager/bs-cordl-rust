use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+DateTimeFormatInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "DateTimeFormatInfo", feature = "System+Globalization+DateTimeFormatInfo")]
    class DateTimeFormatInfo: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::IFormatProvider,
        }
        fields {
            pub _cultureData: __il::Gc<crate::System::Globalization::CultureData>,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _langName: __il::Gc<__il::Il2CppString>,
            pub _compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>,
            pub _cultureInfo: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub amDesignator: __il::Gc<__il::Il2CppString>,
            pub pmDesignator: __il::Gc<__il::Il2CppString>,
            pub dateSeparator: __il::Gc<__il::Il2CppString>,
            pub generalShortTimePattern: __il::Gc<__il::Il2CppString>,
            pub generalLongTimePattern: __il::Gc<__il::Il2CppString>,
            pub timeSeparator: __il::Gc<__il::Il2CppString>,
            pub monthDayPattern: __il::Gc<__il::Il2CppString>,
            pub dateTimeOffsetPattern: __il::Gc<__il::Il2CppString>,
            pub calendar: __il::Gc<crate::System::Globalization::Calendar>,
            pub firstDayOfWeek: i32,
            pub calendarWeekRule: i32,
            pub fullDateTimePattern: __il::Gc<__il::Il2CppString>,
            pub abbreviatedDayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_superShortDayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub dayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub abbreviatedMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub monthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub genitiveMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_genitiveAbbreviatedMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub leapYearMonthNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub longDatePattern: __il::Gc<__il::Il2CppString>,
            pub shortDatePattern: __il::Gc<__il::Il2CppString>,
            pub yearMonthPattern: __il::Gc<__il::Il2CppString>,
            pub longTimePattern: __il::Gc<__il::Il2CppString>,
            pub shortTimePattern: __il::Gc<__il::Il2CppString>,
            pub allYearMonthPatterns: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub allShortDatePatterns: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub allLongDatePatterns: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub allShortTimePatterns: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub allLongTimePatterns: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_eraNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_abbrevEraNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_abbrevEnglishEraNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub optionalCalendars: __il::Gc<__il::Il2CppArray<crate::System::Globalization::CalendarId>>,
            pub _isReadOnly: bool,
            pub formatFlags: crate::System::Globalization::DateTimeFormatFlags,
            pub _fullTimeSpanPositivePattern: __il::Gc<__il::Il2CppString>,
            pub _fullTimeSpanNegativePattern: __il::Gc<__il::Il2CppString>,
            pub _dtfiTokenHash: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::DateTimeFormatInfo_TokenHashValue>>>,
        }
        consts {
            CJKDaySuff: &'static str = "\\u{65e5}";
            CJKHourSuff: &'static str = "\\u{6642}";
            CJKMinuteSuff: &'static str = "\\u{5206}";
            CJKMonthSuff: &'static str = "\\u{6708}";
            CJKSecondSuff: &'static str = "\\u{79d2}";
            CJKYearSuff: &'static str = "\\u{5e74}";
            ChineseHourSuff: &'static str = "\\u{65f6}";
            DEFAULT_ALL_DATETIMES_SIZE: i32 = 132i32;
            EnglishLangName: &'static str = "en";
            GMTName: &'static str = "GMT";
            IgnorableComma: &'static str = ",";
            IgnorablePeriod: &'static str = ".";
            JapaneseEraStart: &'static str = "\\u{5143}";
            JapaneseLangName: &'static str = "ja";
            KoreanDaySuff: &'static str = "\\u{c77c}";
            KoreanHourSuff: &'static str = "\\u{c2dc}";
            KoreanLangName: &'static str = "ko";
            KoreanMinuteSuff: &'static str = "\\u{bd84}";
            KoreanMonthSuff: &'static str = "\\u{c6d4}";
            KoreanSecondSuff: &'static str = "\\u{cd08}";
            KoreanYearSuff: &'static str = "\\u{b144}";
            LocalTimeMark: &'static str = "T";
            RoundtripDateTimeUnfixed: &'static str = "yyyy\\'-\\'MM\\'-\\'ddTHH\\':\\'mm\\':\\'ss zzz";
            RoundtripFormat: &'static str = "yyyy\\'-\\'MM\\'-\\'dd\\'T\\'HH\\':\\'mm\\':\\'ss.fffffffK";
            SECOND_PRIME: i32 = 197i32;
            TOKEN_HASH_SIZE: i32 = 199i32;
            ZuluName: &'static str = "Z";
            dateSeparatorOrTimeZoneOffset: &'static str = "-";
            invariantDateSeparator: &'static str = "/";
            invariantTimeSeparator: &'static str = ":";
            rfc1123Pattern: &'static str = "ddd, dd MMM yyyy HH\\':\\'mm\\':\\'ss \\'GMT\\'";
            sortableDateTimePattern: &'static str = "yyyy\\'-\\'MM\\'-\\'dd\\'T\\'HH\\':\\'mm\\':\\'ss";
            universalSortableDateTimePattern: &'static str = "yyyy\\'-\\'MM\\'-\\'dd HH\\':\\'mm\\':\\'ss\\'Z\\'";
        }
        types {
            #[cfg(feature = "System+Globalization+DateTimeFormatInfo+TokenHashValue")]
            pub TokenHashValue = crate::System::Globalization::DateTimeFormatInfo_TokenHashValue;
        }
        methods {
            inst fn AddMonthNames(temp: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::DateTimeFormatInfo_TokenHashValue>>>, monthPostfix: __il::Gc<__il::Il2CppString>);
            inst fn ClearTokenHashTable();
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn CompareStringIgnoreCaseOptimized(string1: __il::Gc<__il::Il2CppString>, offset1: i32, length1: i32, string2: __il::Gc<__il::Il2CppString>, offset2: i32, length2: i32) -> bool;
            inst fn CreateTokenHashTable() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::DateTimeFormatInfo_TokenHashValue>>>;
            inst fn GetAbbreviatedDayName(dayofweek: crate::System::DayOfWeek) -> __il::Gc<__il::Il2CppString>;
            inst fn GetAbbreviatedEraName(era: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetAbbreviatedMonthName(month: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetAllDateTimePatterns(format: __il::Il2CppChar) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetCombinedPatterns(patterns1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, patterns2: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, connectString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetDayName(dayofweek: crate::System::DayOfWeek) -> __il::Gc<__il::Il2CppString>;
            inst fn GetEraName(era: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetFormat(formatType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetInstance(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<crate::System::Globalization::DateTimeFormatInfo>;
            static fn GetJapaneseCalendarDTFI() -> __il::Gc<crate::System::Globalization::DateTimeFormatInfo>;
            static fn GetMergedPatterns(patterns: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, defaultPattern: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetMonthName(month: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetTaiwanCalendarDTFI() -> __il::Gc<crate::System::Globalization::DateTimeFormatInfo>;
            inst fn InitializeFormatFlags() -> crate::System::Globalization::DateTimeFormatFlags;
            inst fn InitializeOverridableProperties(cultureData: __il::Gc<crate::System::Globalization::CultureData>, calendarId: i32);
            inst fn InsertAtCurrentHashNode(hashTable: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::DateTimeFormatInfo_TokenHashValue>>>, str: __il::Gc<__il::Il2CppString>, ch: __il::Il2CppChar, tokenType: crate::System::TokenType, tokenValue: i32, pos: i32, hashcode: i32, hashProbe: i32);
            inst fn InsertHash(hashTable: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::DateTimeFormatInfo_TokenHashValue>>>, str: __il::Gc<__il::Il2CppString>, tokenType: crate::System::TokenType, tokenValue: i32);
            inst fn IsAllowedJapaneseTokenFollowedByNonSpaceLetter(tokenString: __il::Gc<__il::Il2CppString>, nextCh: __il::Il2CppChar) -> bool;
            static fn IsHebrewChar(ch: __il::Il2CppChar) -> bool;
            static fn IsJapaneseCalendar(calendar: __il::Gc<crate::System::Globalization::Calendar>) -> bool;
            ctor fn New_0();
            ctor fn New_CultureData_Calendar1(cultureData: __il::Gc<crate::System::Globalization::CultureData>, cal: __il::Gc<crate::System::Globalization::Calendar>);
            inst fn PopulateSpecialTokenHashTable(temp: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::DateTimeFormatInfo_TokenHashValue>>>, useDateSepAsIgnorableSymbol: __il::ByRefMut<bool>);
            inst fn Tokenize(TokenMask: crate::System::TokenType, tokenType: __il::ByRefMut<crate::System::TokenType>, tokenValue: __il::ByRefMut<i32>, str: __il::ByRefMut<crate::System::__DTString>) -> bool;
            static fn TryParseHebrewNumber(str: __il::ByRefMut<crate::System::__DTString>, badFormat: __il::ByRefMut<bool>, number: __il::ByRefMut<i32>) -> bool;
            static fn ValidateStyles(style: crate::System::Globalization::DateTimeStyles, parameterName: __il::Gc<__il::Il2CppString>);
            inst fn YearMonthAdjustment(year: __il::ByRefMut<i32>, month: __il::ByRefMut<i32>, parsedMonthName: bool) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CultureData_Calendar1(cultureData: __il::Gc<crate::System::Globalization::CultureData>, cal: __il::Gc<crate::System::Globalization::Calendar>) = ".ctor";
            inst fn get_AMDesignator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_AbbreviatedDayNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_AbbreviatedEnglishEraNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_AbbreviatedEraNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_AbbreviatedMonthNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_AllLongDatePatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_AllLongTimePatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_AllShortDatePatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_AllShortTimePatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_AllYearMonthPatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_Calendar() -> __il::Gc<crate::System::Globalization::Calendar>;
            inst fn get_CompareInfo() -> __il::Gc<crate::System::Globalization::CompareInfo>;
            inst fn get_Culture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_CultureName() -> __il::Gc<__il::Il2CppString>;
            static fn get_CurrentInfo() -> __il::Gc<crate::System::Globalization::DateTimeFormatInfo>;
            inst fn get_DateSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DateTimeOffsetPattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DayNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_EraNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_FormatFlags() -> crate::System::Globalization::DateTimeFormatFlags;
            inst fn get_FullDateTimePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FullTimeSpanNegativePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FullTimeSpanPositivePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_GeneralLongTimePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_GeneralShortTimePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HasForceTwoDigitYears() -> bool;
            inst fn get_HasSpacesInDayNames() -> bool;
            inst fn get_HasSpacesInMonthNames() -> bool;
            inst fn get_HasYearMonthAdjustment() -> bool;
            static fn get_InvariantInfo() -> __il::Gc<crate::System::Globalization::DateTimeFormatInfo>;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_LanguageName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LongDatePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LongTimePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MonthDayPattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MonthGenitiveNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_MonthNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_OptionalCalendars() -> __il::Gc<__il::Il2CppArray<crate::System::Globalization::CalendarId>>;
            inst fn get_PMDesignator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RFC1123Pattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ShortDatePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ShortTimePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SortableDateTimePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TimeSeparator() -> __il::Gc<__il::Il2CppString>;
            inst fn get_UnclonedLongDatePatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_UnclonedLongTimePatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_UnclonedShortDatePatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_UnclonedShortTimePatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_UnclonedYearMonthPatterns() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_UniversalSortableDateTimePattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_YearMonthPattern() -> __il::Gc<__il::Il2CppString>;
            inst fn internalGetAbbreviatedDayOfWeekNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetAbbreviatedDayOfWeekNamesCore() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetAbbreviatedMonthNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetAbbreviatedMonthNamesCore() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetDayOfWeekNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetDayOfWeekNamesCore() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetGenitiveMonthNames(abbreviated: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetLeapYearMonthNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetMonthName(month: i32, style: crate::System::Globalization::MonthNameStyles, abbreviated: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn internalGetMonthNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn internalGetMonthNamesCore() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn set_Calendar(value: __il::Gc<crate::System::Globalization::Calendar>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+DateTimeFormatInfo+TokenHashValue")]
cordl_type! {
    #[il2cpp("System.Globalization", "DateTimeFormatInfo/TokenHashValue", feature = "System+Globalization+DateTimeFormatInfo+TokenHashValue")]
    class DateTimeFormatInfo_TokenHashValue: __il::Il2CppObject {
        fields {
            pub tokenString: __il::Gc<__il::Il2CppString>,
            pub tokenType: crate::System::TokenType,
            pub tokenValue: i32,
        }
        methods {
            ctor fn New(tokenString: __il::Gc<__il::Il2CppString>, tokenType: crate::System::TokenType, tokenValue: i32);
            inst fn _ctor(tokenString: __il::Gc<__il::Il2CppString>, tokenType: crate::System::TokenType, tokenValue: i32) = ".ctor";
        }
    }
}
