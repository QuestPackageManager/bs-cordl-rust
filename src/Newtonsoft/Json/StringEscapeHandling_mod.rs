use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+StringEscapeHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "StringEscapeHandling")]
    enum StringEscapeHandling: i32 {
        Default = 0i32,
        EscapeHtml = 2i32,
        EscapeNonAscii = 1i32,
    }
}
