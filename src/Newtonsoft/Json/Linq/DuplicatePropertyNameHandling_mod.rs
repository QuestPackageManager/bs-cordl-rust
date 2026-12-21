use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+DuplicatePropertyNameHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "DuplicatePropertyNameHandling")]
    enum DuplicatePropertyNameHandling: i32 {
        Error = 2i32,
        Ignore = 1i32,
        Replace = 0i32,
    }
}
