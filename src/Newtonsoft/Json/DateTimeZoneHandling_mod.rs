use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+DateTimeZoneHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "DateTimeZoneHandling")]
    enum DateTimeZoneHandling: i32 {
        Local = 0i32,
        RoundtripKind = 3i32,
        Unspecified = 2i32,
        Utc = 1i32,
    }
}
