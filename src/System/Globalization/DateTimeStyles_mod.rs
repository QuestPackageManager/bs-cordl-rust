use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+DateTimeStyles")]
cordl_type! {
    #[il2cpp("System.Globalization", "DateTimeStyles")]
    enum DateTimeStyles: i32 {
        AdjustToUniversal = 16i32,
        AllowInnerWhite = 4i32,
        AllowLeadingWhite = 1i32,
        AllowTrailingWhite = 2i32,
        AllowWhiteSpaces = 7i32,
        AssumeLocal = 32i32,
        AssumeUniversal = 64i32,
        NoCurrentDateDefault = 8i32,
        None = 0i32,
        RoundtripKind = 128i32,
    }
}
