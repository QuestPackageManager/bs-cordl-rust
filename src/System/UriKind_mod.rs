use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriKind")]
cordl_type! {
    #[il2cpp("System", "UriKind")]
    enum UriKind: i32 {
        Absolute = 1i32,
        Relative = 2i32,
        RelativeOrAbsolute = 0i32,
    }
}
