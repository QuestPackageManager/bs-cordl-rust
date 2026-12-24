use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse", feature = "System+Globalization+TimeSpanParse")]
    class TimeSpanParse: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Globalization+TimeSpanParse+ParseFailureKind")]
            pub ParseFailureKind = crate::System::Globalization::TimeSpanParse_ParseFailureKind;
            #[cfg(feature = "System+Globalization+TimeSpanParse+StringParser")]
            pub StringParser = crate::System::Globalization::TimeSpanParse_StringParser;
            #[cfg(feature = "System+Globalization+TimeSpanParse+TTT")]
            pub TTT = crate::System::Globalization::TimeSpanParse_TTT;
            #[cfg(feature = "System+Globalization+TimeSpanParse+TimeSpanRawInfo")]
            pub TimeSpanRawInfo = crate::System::Globalization::TimeSpanParse_TimeSpanRawInfo;
            #[cfg(feature = "System+Globalization+TimeSpanParse+TimeSpanResult")]
            pub TimeSpanResult = crate::System::Globalization::TimeSpanParse_TimeSpanResult;
            #[cfg(feature = "System+Globalization+TimeSpanParse+TimeSpanStandardStyles")]
            pub TimeSpanStandardStyles = crate::System::Globalization::TimeSpanParse_TimeSpanStandardStyles;
            #[cfg(feature = "System+Globalization+TimeSpanParse+TimeSpanToken")]
            pub TimeSpanToken = crate::System::Globalization::TimeSpanParse_TimeSpanToken;
            #[cfg(feature = "System+Globalization+TimeSpanParse+TimeSpanTokenizer")]
            pub TimeSpanTokenizer = crate::System::Globalization::TimeSpanParse_TimeSpanTokenizer;
        }
        methods {
            static fn Parse(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::TimeSpan;
            static fn ParseExactDigits_ByRefMut0(tokenizer: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanTokenizer>, minDigitLength: i32, result: __il::ByRefMut<i32>) -> bool = "ParseExactDigits";
            static fn ParseExactDigits_i32_ByRefMut_ByRefMut1(tokenizer: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanTokenizer>, minDigitLength: i32, maxDigitLength: i32, zeroes: __il::ByRefMut<i32>, result: __il::ByRefMut<i32>) -> bool = "ParseExactDigits";
            static fn ParseExactLiteral(tokenizer: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanTokenizer>, enquotedString: __il::Gc<crate::System::Text::StringBuilder>) -> bool;
            static fn Pow10(pow: i32) -> i64;
            static fn ProcessTerminalState(raw: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanRawInfo>, style: crate::System::Globalization::TimeSpanParse_TimeSpanStandardStyles, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn ProcessTerminal_D(raw: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanRawInfo>, style: crate::System::Globalization::TimeSpanParse_TimeSpanStandardStyles, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn ProcessTerminal_DHMSF(raw: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanRawInfo>, style: crate::System::Globalization::TimeSpanParse_TimeSpanStandardStyles, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn ProcessTerminal_HM(raw: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanRawInfo>, style: crate::System::Globalization::TimeSpanParse_TimeSpanStandardStyles, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn ProcessTerminal_HMS_F_D(raw: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanRawInfo>, style: crate::System::Globalization::TimeSpanParse_TimeSpanStandardStyles, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn ProcessTerminal_HM_S_D(raw: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanRawInfo>, style: crate::System::Globalization::TimeSpanParse_TimeSpanStandardStyles, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn TryParseByFormat(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, styles: crate::System::Globalization::TimeSpanStyles, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn TryParseExact(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formatProvider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::TimeSpanStyles, result: __il::ByRefMut<crate::System::TimeSpan>) -> bool;
            static fn TryParseExactTimeSpan(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formatProvider: __il::Gc<crate::System::IFormatProvider>, styles: crate::System::Globalization::TimeSpanStyles, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn TryParseTimeSpan(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, style: crate::System::Globalization::TimeSpanParse_TimeSpanStandardStyles, formatProvider: __il::Gc<crate::System::IFormatProvider>, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn TryParseTimeSpanConstant(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            static fn TryTimeToTicks(positive: bool, days: crate::System::Globalization::TimeSpanParse_TimeSpanToken, hours: crate::System::Globalization::TimeSpanParse_TimeSpanToken, minutes: crate::System::Globalization::TimeSpanParse_TimeSpanToken, seconds: crate::System::Globalization::TimeSpanParse_TimeSpanToken, fraction: crate::System::Globalization::TimeSpanParse_TimeSpanToken, result: __il::ByRefMut<i64>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse+ParseFailureKind")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse/ParseFailureKind")]
    enum TimeSpanParse_ParseFailureKind: u8 {
        ArgumentNull = 1u8,
        Format = 2u8,
        FormatWithParameter = 3u8,
        None = 0u8,
        Overflow = 4u8,
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse+StringParser")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse/StringParser", feature = "System+Globalization+TimeSpanParse+StringParser")]
    struct TimeSpanParse_StringParser {
        fields {
            pub _str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _ch: __il::Il2CppChar,
            pub _pos: i32,
            pub _len: i32,
        }
        methods {
            inst fn NextChar();
            inst fn NextNonDigit() -> __il::Il2CppChar;
            inst fn ParseInt(max: i32, i: __il::ByRefMut<i32>, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            inst fn ParseTime(_cordl_time: __il::ByRefMut<i64>, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            inst fn SkipBlanks();
            inst fn TryParse(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse+TTT")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse/TTT")]
    enum TimeSpanParse_TTT: u8 {
        End = 1u8,
        None = 0u8,
        Num = 2u8,
        NumOverflow = 4u8,
        Sep = 3u8,
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse+TimeSpanRawInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse/TimeSpanRawInfo", feature = "System+Globalization+TimeSpanParse+TimeSpanRawInfo")]
    struct TimeSpanParse_TimeSpanRawInfo {
        fields {
            pub _lastSeenTTT: crate::System::Globalization::TimeSpanParse_TTT,
            pub _tokenCount: i32,
            pub _sepCount: i32,
            pub _numCount: i32,
            pub _posLoc: crate::System::Globalization::TimeSpanFormat_FormatLiterals,
            pub _negLoc: crate::System::Globalization::TimeSpanFormat_FormatLiterals,
            pub _posLocInit: bool,
            pub _negLocInit: bool,
            pub _fullPosPattern: __il::Gc<__il::Il2CppString>,
            pub _fullNegPattern: __il::Gc<__il::Il2CppString>,
            pub _numbers0: crate::System::Globalization::TimeSpanParse_TimeSpanToken,
            pub _numbers1: crate::System::Globalization::TimeSpanParse_TimeSpanToken,
            pub _numbers2: crate::System::Globalization::TimeSpanParse_TimeSpanToken,
            pub _numbers3: crate::System::Globalization::TimeSpanParse_TimeSpanToken,
            pub _numbers4: crate::System::Globalization::TimeSpanParse_TimeSpanToken,
            pub _literals0: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _literals1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _literals2: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _literals3: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _literals4: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _literals5: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
        }
        methods {
            inst fn AddNum(num: crate::System::Globalization::TimeSpanParse_TimeSpanToken, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            inst fn AddSep(sep: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            inst fn FullAppCompatMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn FullDHMMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn FullDHMSMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn FullDMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn FullHMMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn FullHMSFMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn FullHMSMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn FullMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn Init(dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>);
            inst fn PartialAppCompatMatch(pattern: crate::System::Globalization::TimeSpanFormat_FormatLiterals) -> bool;
            inst fn ProcessToken(tok: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanToken>, result: __il::ByRefMut<crate::System::Globalization::TimeSpanParse_TimeSpanResult>) -> bool;
            inst fn get_NegativeInvariant() -> crate::System::Globalization::TimeSpanFormat_FormatLiterals;
            inst fn get_NegativeLocalized() -> crate::System::Globalization::TimeSpanFormat_FormatLiterals;
            inst fn get_PositiveInvariant() -> crate::System::Globalization::TimeSpanFormat_FormatLiterals;
            inst fn get_PositiveLocalized() -> crate::System::Globalization::TimeSpanFormat_FormatLiterals;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse+TimeSpanResult")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse/TimeSpanResult", feature = "System+Globalization+TimeSpanParse+TimeSpanResult")]
    struct TimeSpanParse_TimeSpanResult {
        fields {
            pub parsedTimeSpan: crate::System::TimeSpan,
            pub _throwOnFailure: bool,
        }
        methods {
            inst fn SetFailure(kind: crate::System::Globalization::TimeSpanParse_ParseFailureKind, resourceKey: __il::Gc<__il::Il2CppString>, messageArgument: __il::Gc<__il::Il2CppObject>, argumentName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor(throwOnFailure: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse+TimeSpanStandardStyles")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse/TimeSpanStandardStyles")]
    enum TimeSpanParse_TimeSpanStandardStyles: u8 {
        Any = 3u8,
        Invariant = 1u8,
        Localized = 2u8,
        None = 0u8,
        RequireFull = 4u8,
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse+TimeSpanToken")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse/TimeSpanToken", feature = "System+Globalization+TimeSpanParse+TimeSpanToken")]
    struct TimeSpanParse_TimeSpanToken {
        fields {
            pub _ttt: crate::System::Globalization::TimeSpanParse_TTT,
            pub _num: i32,
            pub _zeroes: i32,
            pub _sep: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
        }
        methods {
            inst fn IsInvalidFraction() -> bool;
            inst fn _ctor_TimeSpanParse_TTT0(_cordl_type: crate::System::Globalization::TimeSpanParse_TTT) = ".ctor";
            inst fn _ctor_TimeSpanParse_TTT_i32_i32_ReadOnlySpan_1_3(_cordl_type: crate::System::Globalization::TimeSpanParse_TTT, number: i32, leadingZeroes: i32, separator: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) = ".ctor";
            inst fn _ctor_i32_1(number: i32) = ".ctor";
            inst fn _ctor_i32_i32_2(number: i32, leadingZeroes: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanParse+TimeSpanTokenizer")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanParse/TimeSpanTokenizer", feature = "System+Globalization+TimeSpanParse+TimeSpanTokenizer")]
    struct TimeSpanParse_TimeSpanTokenizer {
        fields {
            pub _value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _pos: i32,
        }
        methods {
            inst fn BackOne();
            inst fn GetNextToken() -> crate::System::Globalization::TimeSpanParse_TimeSpanToken;
            inst fn _ctor_ReadOnlySpan_1_0(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) = ".ctor";
            inst fn _ctor_i32_1(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, startPosition: i32) = ".ctor";
            inst fn get_EOL() -> bool;
            inst fn get_NextChar() -> __il::Il2CppChar;
        }
    }
}
