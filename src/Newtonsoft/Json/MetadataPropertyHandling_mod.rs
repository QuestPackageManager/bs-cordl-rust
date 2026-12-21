use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+MetadataPropertyHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "MetadataPropertyHandling")]
    enum MetadataPropertyHandling: i32 {
        Default = 0i32,
        Ignore = 2i32,
        ReadAhead = 1i32,
    }
}
