use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+ColorMode")]
cordl_type! {
    #[il2cpp("TMPro", "ColorMode")]
    enum ColorMode: i32 {
        FourCornersGradient = 3i32,
        HorizontalGradient = 1i32,
        Single = 0i32,
        VerticalGradient = 2i32,
    }
}
