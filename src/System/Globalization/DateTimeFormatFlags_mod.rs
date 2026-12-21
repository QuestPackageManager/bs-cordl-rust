use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+DateTimeFormatFlags")]
cordl_type! {
    #[il2cpp("System.Globalization", "DateTimeFormatFlags")]
    enum DateTimeFormatFlags: i32 {
        None = 0i32,
        NotInitialized = -1i32,
        UseDigitPrefixInTokens = 32i32,
        UseGenitiveMonth = 1i32,
        UseHebrewRule = 8i32,
        UseLeapYearMonth = 2i32,
        UseSpacesInDayNames = 16i32,
        UseSpacesInMonthNames = 4i32,
    }
}
