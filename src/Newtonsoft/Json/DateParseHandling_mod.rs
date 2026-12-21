use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+DateParseHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "DateParseHandling")]
    enum DateParseHandling: i32 {
        DateTime = 1i32,
        DateTimeOffset = 2i32,
        None = 0i32,
    }
}
