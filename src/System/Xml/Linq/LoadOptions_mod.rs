use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+LoadOptions")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "LoadOptions")]
    enum LoadOptions: i32 {
        None = 0i32,
        PreserveWhitespace = 1i32,
        SetBaseUri = 2i32,
        SetLineInfo = 4i32,
    }
}
