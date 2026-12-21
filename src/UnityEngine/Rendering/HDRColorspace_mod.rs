use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HDRColorspace")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HDRColorspace")]
    enum HDRColorspace: i32 {
        P3D65 = 2i32,
        Rec2020 = 1i32,
        Rec709 = 0i32,
    }
}
