use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ParsingInfo")]
cordl_type! {
    #[il2cpp("System", "ParsingInfo", feature = "System+ParsingInfo")]
    struct ParsingInfo {
        fields {
            pub calendar: __il::Gc<crate::System::Globalization::Calendar>,
            pub dayOfWeek: i32,
            pub timeMark: crate::System::DateTimeParse_TM,
            pub fUseHour12: bool,
            pub fUseTwoDigitYear: bool,
            pub fAllowInnerWhite: bool,
            pub fAllowTrailingWhite: bool,
            pub fCustomNumberParser: bool,
            pub parseNumberDelegate: __il::Gc<crate::System::DateTimeParse_MatchNumberDelegate>,
        }
        methods {
            inst fn Init();
        }
    }
}
