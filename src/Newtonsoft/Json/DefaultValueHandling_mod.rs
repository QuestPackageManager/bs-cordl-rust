use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+DefaultValueHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "DefaultValueHandling")]
    enum DefaultValueHandling: i32 {
        Ignore = 1i32,
        IgnoreAndPopulate = 3i32,
        Include = 0i32,
        Populate = 2i32,
    }
}
