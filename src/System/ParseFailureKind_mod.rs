use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ParseFailureKind")]
cordl_type! {
    #[il2cpp("System", "ParseFailureKind")]
    enum ParseFailureKind: i32 {
        ArgumentNull = 1i32,
        Format = 2i32,
        FormatBadDateTimeCalendar = 7i32,
        FormatWithFormatSpecifier = 5i32,
        FormatWithOriginalDateTime = 4i32,
        FormatWithOriginalDateTimeAndParameter = 6i32,
        FormatWithParameter = 3i32,
        None = 0i32,
    }
}
