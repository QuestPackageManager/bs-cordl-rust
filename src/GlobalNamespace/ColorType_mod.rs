use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorType")]
cordl_type! {
    #[il2cpp("", "ColorType")]
    enum ColorType: i32 {
        ColorA = 0i32,
        ColorB = 1i32,
        None = -1i32,
    }
}
