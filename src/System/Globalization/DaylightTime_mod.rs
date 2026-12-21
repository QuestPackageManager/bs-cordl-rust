use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+DaylightTime")]
cordl_type! {
    #[il2cpp("System.Globalization", "DaylightTime", feature = "System+Globalization+DaylightTime")]
    class DaylightTime: __il::Il2CppObject {
        fields {
            pub _start: crate::System::DateTime,
            pub _end: crate::System::DateTime,
            pub _delta: crate::System::TimeSpan,
        }
        methods {
            ctor fn New(start: crate::System::DateTime, end: crate::System::DateTime, delta: crate::System::TimeSpan);
            inst fn _ctor(start: crate::System::DateTime, end: crate::System::DateTime, delta: crate::System::TimeSpan) = ".ctor";
            inst fn get_Delta() -> crate::System::TimeSpan;
            inst fn get_End() -> crate::System::DateTime;
            inst fn get_Start() -> crate::System::DateTime;
        }
    }
}
