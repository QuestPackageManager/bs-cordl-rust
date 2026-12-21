use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+NullValueHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "NullValueHandling")]
    enum NullValueHandling: i32 {
        Ignore = 1i32,
        Include = 0i32,
    }
}
