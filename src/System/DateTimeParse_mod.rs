use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DateTimeParse")]
cordl_type! {
    #[il2cpp("System", "DateTimeParse", feature = "System+DateTimeParse")]
    class DateTimeParse: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+DateTimeParse+DS")]
            pub DS = crate::System::DateTimeParse_DS;
            #[cfg(feature = "System+DateTimeParse+DTT")]
            pub DTT = crate::System::DateTimeParse_DTT;
            #[cfg(feature = "System+DateTimeParse+MatchNumberDelegate")]
            pub MatchNumberDelegate = crate::System::DateTimeParse_MatchNumberDelegate;
            #[cfg(feature = "System+DateTimeParse+TM")]
            pub TM = crate::System::DateTimeParse_TM;
        }
        methods {
            static fn AdjustHour(hour: __il::ByRefMut<i32>, timeMark: crate::System::DateTimeParse_TM) -> bool;
            static fn AdjustTimeMark(dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>);
            static fn AdjustTimeZoneToLocal(result: __il::ByRefMut<crate::System::DateTimeResult>, bTimeOnly: bool) -> bool;
            static fn AdjustTimeZoneToUniversal(result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool;
            static fn CheckDefaultDateTime(result: __il::ByRefMut<crate::System::DateTimeResult>, cal: __il::ByRefMut<__il::Gc<crate::System::Globalization::Calendar>>, styles: crate::System::Globalization::DateTimeStyles) -> bool;
            static fn CheckNewValue(currentValue: __il::ByRefMut<i32>, newValue: i32, patternChar: __il::Il2CppChar, result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool;
            static fn DateTimeOffsetTimeZonePostProcessing(str: __il::ByRefMut<crate::System::__DTString>, result: __il::ByRefMut<crate::System::DateTimeResult>, styles: crate::System::Globalization::DateTimeStyles) -> bool;
            static fn DetermineTimeZoneAdjustments(str: __il::ByRefMut<crate::System::__DTString>, result: __il::ByRefMut<crate::System::DateTimeResult>, styles: crate::System::Globalization::DateTimeStyles, bTimeOnly: bool) -> bool;
            static fn DoStrictParse(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formatParam: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::DateTimeStyles, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool;
            static fn ExpandPredefinedFormat(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::ByRefMut<__il::Gc<crate::System::Globalization::DateTimeFormatInfo>>, parseInfo: __il::ByRefMut<crate::System::ParsingInfo>, result: __il::ByRefMut<crate::System::DateTimeResult>) -> __il::Gc<__il::Il2CppString>;
            static fn GetDateOfDSN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>) -> bool;
            static fn GetDateOfNDS(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>) -> bool;
            static fn GetDateOfNNDS(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetDateTimeNow(result: __il::ByRefMut<crate::System::DateTimeResult>, styles: __il::ByRefMut<crate::System::Globalization::DateTimeStyles>) -> crate::System::DateTime;
            static fn GetDateTimeParseException(result: __il::ByRefMut<crate::System::DateTimeResult>) -> __il::Gc<crate::System::Exception>;
            static fn GetDayOfMN(result: __il::ByRefMut<crate::System::DateTimeResult>, styles: __il::ByRefMut<crate::System::Globalization::DateTimeStyles>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetDayOfMNN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetDayOfNM(result: __il::ByRefMut<crate::System::DateTimeResult>, styles: __il::ByRefMut<crate::System::Globalization::DateTimeStyles>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetDayOfNN(result: __il::ByRefMut<crate::System::DateTimeResult>, styles: __il::ByRefMut<crate::System::Globalization::DateTimeStyles>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetDayOfNNN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetDayOfNNY(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetDayOfYM(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>) -> bool;
            static fn GetDayOfYMN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>) -> bool;
            static fn GetDayOfYN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>) -> bool;
            static fn GetDayOfYNN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetDefaultYear(result: __il::ByRefMut<crate::System::DateTimeResult>, styles: __il::ByRefMut<crate::System::Globalization::DateTimeStyles>);
            static fn GetHebrewDayOfNM(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn GetJapaneseCalendarDefaultInstance() -> __il::Gc<crate::System::Globalization::Calendar>;
            static fn GetMonthDayOrder(pattern: __il::Gc<__il::Il2CppString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, order: __il::ByRefMut<i32>) -> bool;
            static fn GetTaiwanCalendarDefaultInstance() -> __il::Gc<crate::System::Globalization::Calendar>;
            static fn GetTimeOfN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>) -> bool;
            static fn GetTimeOfNN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>) -> bool;
            static fn GetTimeOfNNN(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>) -> bool;
            static fn GetTimeZoneName(str: __il::ByRefMut<crate::System::__DTString>) -> bool;
            static fn GetYearMonthDayOrder(datePattern: __il::Gc<__il::Il2CppString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, order: __il::ByRefMut<i32>) -> bool;
            static fn GetYearMonthOrder(pattern: __il::Gc<__il::Il2CppString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, order: __il::ByRefMut<i32>) -> bool;
            static fn HandleTimeZone(str: __il::ByRefMut<crate::System::__DTString>, result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool;
            static fn IsDigit(ch: __il::Il2CppChar) -> bool;
            static fn Lex(dps: crate::System::DateTimeParse_DS, str: __il::ByRefMut<crate::System::__DTString>, dtok: __il::ByRefMut<crate::System::DateTimeToken>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, result: __il::ByRefMut<crate::System::DateTimeResult>, dtfi: __il::ByRefMut<__il::Gc<crate::System::Globalization::DateTimeFormatInfo>>, styles: crate::System::Globalization::DateTimeStyles) -> bool;
            static fn MatchAbbreviatedDayName(str: __il::ByRefMut<crate::System::__DTString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<i32>) -> bool;
            static fn MatchAbbreviatedMonthName(str: __il::ByRefMut<crate::System::__DTString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<i32>) -> bool;
            static fn MatchAbbreviatedTimeMark(str: __il::ByRefMut<crate::System::__DTString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<crate::System::DateTimeParse_TM>) -> bool;
            static fn MatchDayName(str: __il::ByRefMut<crate::System::__DTString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<i32>) -> bool;
            static fn MatchEraName(str: __il::ByRefMut<crate::System::__DTString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<i32>) -> bool;
            static fn MatchHebrewDigits(str: __il::ByRefMut<crate::System::__DTString>, digitLen: i32, number: __il::ByRefMut<i32>) -> bool;
            static fn MatchMonthName(str: __il::ByRefMut<crate::System::__DTString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<i32>) -> bool;
            static fn MatchTimeMark(str: __il::ByRefMut<crate::System::__DTString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<crate::System::DateTimeParse_TM>) -> bool;
            static fn MatchWord(str: __il::ByRefMut<crate::System::__DTString>, target: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ParseByFormat(str: __il::ByRefMut<crate::System::__DTString>, format: __il::ByRefMut<crate::System::__DTString>, parseInfo: __il::ByRefMut<crate::System::ParsingInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool;
            static fn ParseDigits_ByRefMut0(str: __il::ByRefMut<crate::System::__DTString>, digitLen: i32, result: __il::ByRefMut<i32>) -> bool = "ParseDigits";
            static fn ParseDigits_i32_ByRefMut1(str: __il::ByRefMut<crate::System::__DTString>, minDigitLen: i32, maxDigitLen: i32, result: __il::ByRefMut<i32>) -> bool = "ParseDigits";
            static fn ParseExactMultiple(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formats: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, style: crate::System::Globalization::DateTimeStyles) -> crate::System::DateTime;
            static fn ParseExact_ByRefMut1(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, style: crate::System::Globalization::DateTimeStyles, offset: __il::ByRefMut<crate::System::TimeSpan>) -> crate::System::DateTime = "ParseExact";
            static fn ParseExact_ReadOnlySpan_1_ReadOnlySpan_1_DateTimeFormatInfo_DateTimeStyles0(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, style: crate::System::Globalization::DateTimeStyles) -> crate::System::DateTime = "ParseExact";
            static fn ParseFraction(str: __il::ByRefMut<crate::System::__DTString>, result: __il::ByRefMut<f64>) -> bool;
            static fn ParseFractionExact(str: __il::ByRefMut<crate::System::__DTString>, maxDigitLen: i32, result: __il::ByRefMut<f64>) -> bool;
            static fn ParseISO8601(raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, str: __il::ByRefMut<crate::System::__DTString>, styles: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool;
            static fn ParseJapaneseEraStart(str: __il::ByRefMut<crate::System::__DTString>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn ParseSign(str: __il::ByRefMut<crate::System::__DTString>, result: __il::ByRefMut<bool>) -> bool;
            static fn ParseTimeZone(str: __il::ByRefMut<crate::System::__DTString>, result: __il::ByRefMut<crate::System::TimeSpan>) -> bool;
            static fn ParseTimeZoneOffset(str: __il::ByRefMut<crate::System::__DTString>, len: i32, result: __il::ByRefMut<crate::System::TimeSpan>) -> bool;
            static fn Parse_ByRefMut1(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, styles: crate::System::Globalization::DateTimeStyles, offset: __il::ByRefMut<crate::System::TimeSpan>) -> crate::System::DateTime = "Parse";
            static fn Parse_ReadOnlySpan_1_DateTimeFormatInfo_DateTimeStyles0(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, styles: crate::System::Globalization::DateTimeStyles) -> crate::System::DateTime = "Parse";
            static fn ProcessDateTimeSuffix(result: __il::ByRefMut<crate::System::DateTimeResult>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtok: __il::ByRefMut<crate::System::DateTimeToken>) -> bool;
            static fn ProcessHebrewTerminalState(dps: crate::System::DateTimeParse_DS, str: __il::ByRefMut<crate::System::__DTString>, result: __il::ByRefMut<crate::System::DateTimeResult>, styles: __il::ByRefMut<crate::System::Globalization::DateTimeStyles>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn ProcessTerminalState(dps: crate::System::DateTimeParse_DS, str: __il::ByRefMut<crate::System::__DTString>, result: __il::ByRefMut<crate::System::DateTimeResult>, styles: __il::ByRefMut<crate::System::Globalization::DateTimeStyles>, raw: __il::ByRefMut<crate::System::DateTimeRawInfo>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>) -> bool;
            static fn SetDateDMY(result: __il::ByRefMut<crate::System::DateTimeResult>, day: i32, month: i32, year: i32) -> bool;
            static fn SetDateMDY(result: __il::ByRefMut<crate::System::DateTimeResult>, month: i32, day: i32, year: i32) -> bool;
            static fn SetDateYDM(result: __il::ByRefMut<crate::System::DateTimeResult>, year: i32, day: i32, month: i32) -> bool;
            static fn SetDateYMD(result: __il::ByRefMut<crate::System::DateTimeResult>, year: i32, month: i32, day: i32) -> bool;
            static fn TryAdjustYear(result: __il::ByRefMut<crate::System::DateTimeResult>, year: i32, adjustedYear: __il::ByRefMut<i32>) -> bool;
            static fn TryParseExactMultiple_ByRefMut0(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formats: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, style: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTime>, offset: __il::ByRefMut<crate::System::TimeSpan>) -> bool = "TryParseExactMultiple";
            static fn TryParseExactMultiple_ReadOnlySpan_1_Il2CppArray_DateTimeFormatInfo_DateTimeStyles_ByRefMut1(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formats: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, style: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool = "TryParseExactMultiple";
            static fn TryParseExact_ByRefMut1(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, style: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTime>, offset: __il::ByRefMut<crate::System::TimeSpan>) -> bool = "TryParseExact";
            static fn TryParseExact_ReadOnlySpan_1_ReadOnlySpan_1_DateTimeFormatInfo_DateTimeStyles_ByRefMut0(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, style: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTime>) -> bool = "TryParseExact";
            static fn TryParseExact_ReadOnlySpan_1_ReadOnlySpan_1_DateTimeFormatInfo_DateTimeStyles_ByRefMut2(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, style: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool = "TryParseExact";
            static fn TryParseQuoteString(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, pos: i32, result: __il::Gc<crate::System::Text::StringBuilder>, returnValue: __il::ByRefMut<i32>) -> bool;
            static fn TryParse_ByRefMut1(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, styles: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTime>, offset: __il::ByRefMut<crate::System::TimeSpan>) -> bool = "TryParse";
            static fn TryParse_ReadOnlySpan_1_DateTimeFormatInfo_DateTimeStyles_ByRefMut0(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, styles: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTime>) -> bool = "TryParse";
            static fn TryParse_ReadOnlySpan_1_DateTimeFormatInfo_DateTimeStyles_ByRefMut2(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, styles: crate::System::Globalization::DateTimeStyles, result: __il::ByRefMut<crate::System::DateTimeResult>) -> bool = "TryParse";
            static fn VerifyValidPunctuation(str: __il::ByRefMut<crate::System::__DTString>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+DateTimeParse+DS")]
cordl_type! {
    #[il2cpp("System", "DateTimeParse/DS")]
    enum DateTimeParse_DS: i32 {
        BEGIN = 0i32,
        DX_DS = 26i32,
        DX_DSN = 27i32,
        DX_MN = 23i32,
        DX_MNN = 25i32,
        DX_NDS = 28i32,
        DX_NM = 24i32,
        DX_NN = 21i32,
        DX_NNDS = 29i32,
        DX_NNN = 22i32,
        DX_NNY = 38i32,
        DX_YM = 33i32,
        DX_YMN = 31i32,
        DX_YN = 32i32,
        DX_YNN = 30i32,
        D_M = 6i32,
        D_MN = 7i32,
        D_MNd = 9i32,
        D_NDS = 10i32,
        D_NM = 8i32,
        D_NN = 4i32,
        D_NNd = 5i32,
        D_Nd = 3i32,
        D_S = 16i32,
        D_Y = 11i32,
        D_YM = 14i32,
        D_YMd = 15i32,
        D_YN = 12i32,
        D_YNd = 13i32,
        ERROR = 20i32,
        N = 1i32,
        NN = 2i32,
        TX_N = 34i32,
        TX_NN = 35i32,
        TX_NNN = 36i32,
        TX_TS = 37i32,
        T_NNt = 19i32,
        T_Nt = 18i32,
        T_S = 17i32,
    }
}
#[cfg(feature = "cordl_class_System+DateTimeParse+DTT")]
cordl_type! {
    #[il2cpp("System", "DateTimeParse/DTT")]
    enum DateTimeParse_DTT: i32 {
        DayOfWeek = 11i32,
        End = 0i32,
        Era = 16i32,
        Max = 20i32,
        MonthDatesep = 8i32,
        MonthEnd = 6i32,
        MonthSpace = 7i32,
        NumAmpm = 2i32,
        NumDatesep = 4i32,
        NumDatesuff = 9i32,
        NumEnd = 1i32,
        NumLocalTimeMark = 19i32,
        NumSpace = 3i32,
        NumTimesep = 5i32,
        NumTimesuff = 10i32,
        NumUTCTimeMark = 17i32,
        TimeZone = 15i32,
        Unk = 18i32,
        YearDateSep = 13i32,
        YearEnd = 14i32,
        YearSpace = 12i32,
    }
}
#[cfg(feature = "cordl_class_System+DateTimeParse+MatchNumberDelegate")]
cordl_type! {
    #[il2cpp("System", "DateTimeParse/MatchNumberDelegate", feature = "System+DateTimeParse+MatchNumberDelegate")]
    class DateTimeParse_MatchNumberDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(str: __il::ByRefMut<crate::System::__DTString>, digitLen: i32, result: __il::ByRefMut<i32>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+DateTimeParse+TM")]
cordl_type! {
    #[il2cpp("System", "DateTimeParse/TM")]
    enum DateTimeParse_TM: i32 {
        AM = 0i32,
        NotSet = -1i32,
        PM = 1i32,
    }
}
