use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriFormat")]
cordl_type! {
    #[il2cpp("System", "UriFormat")]
    enum UriFormat: i32 {
        SafeUnescaped = 3i32,
        Unescaped = 2i32,
        UriEscaped = 1i32,
    }
}
