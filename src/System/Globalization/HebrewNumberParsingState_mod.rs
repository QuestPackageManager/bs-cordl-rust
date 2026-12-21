use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+HebrewNumberParsingState")]
cordl_type! {
    #[il2cpp("System.Globalization", "HebrewNumberParsingState")]
    enum HebrewNumberParsingState: i32 {
        ContinueParsing = 3i32,
        FoundEndOfHebrewNumber = 2i32,
        InvalidHebrewNumber = 0i32,
        NotHebrewDigit = 1i32,
    }
}
