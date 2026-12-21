use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ColorWriteMask")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ColorWriteMask")]
    enum ColorWriteMask: i32 {
        All = 15i32,
        Alpha = 1i32,
        Blue = 2i32,
        Green = 4i32,
        Red = 8i32,
    }
}
