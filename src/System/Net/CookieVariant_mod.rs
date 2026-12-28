use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CookieVariant")]
cordl_type! {
    #[il2cpp("System.Net", "CookieVariant")]
    enum CookieVariant: i32 {
        Unknown = 0i32,
        Plain = 1i32,
        Default = 2i32,
        Rfc2965 = 3i32,
        ;
        Rfc2109 = Default,
    }
}
