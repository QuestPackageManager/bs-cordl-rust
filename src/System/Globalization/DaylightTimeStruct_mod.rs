use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+DaylightTimeStruct")]
cordl_type! {
    #[il2cpp("System.Globalization", "DaylightTimeStruct", feature = "System+Globalization+DaylightTimeStruct")]
    struct DaylightTimeStruct {
        fields {
            pub Start: crate::System::DateTime,
            pub End: crate::System::DateTime,
            pub Delta: crate::System::TimeSpan,
        }
        methods {
            inst fn _ctor(start: crate::System::DateTime, end: crate::System::DateTime, delta: crate::System::TimeSpan) = ".ctor";
        }
    }
}
