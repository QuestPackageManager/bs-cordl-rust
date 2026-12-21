use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+Orientation")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "Orientation")]
    enum Orientation: i32 {
        CCW = 1i32,
        CW = 0i32,
        Collinear = 2i32,
    }
}
