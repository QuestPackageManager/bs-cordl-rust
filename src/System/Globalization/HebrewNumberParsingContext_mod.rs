use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+HebrewNumberParsingContext")]
cordl_type! {
    #[il2cpp("System.Globalization", "HebrewNumberParsingContext", feature = "System+Globalization+HebrewNumberParsingContext")]
    struct HebrewNumberParsingContext {
        fields {
            pub state: crate::System::Globalization::HebrewNumber_HS,
            pub result: i32,
        }
        methods {
            inst fn _ctor(result: i32) = ".ctor";
        }
    }
}
