use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+FORMATFLAGS")]
cordl_type! {
    #[il2cpp("System.Globalization", "FORMATFLAGS")]
    enum FORMATFLAGS: i32 {
        None = 0i32,
        UseDigitPrefixInTokens = 32i32,
        UseGenitiveMonth = 1i32,
        UseHebrewParsing = 8i32,
        UseLeapYearMonth = 2i32,
        UseSpacesInDayNames = 16i32,
        UseSpacesInMonthNames = 4i32,
    }
}
