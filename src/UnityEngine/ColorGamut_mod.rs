use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ColorGamut")]
cordl_type! {
    #[il2cpp("UnityEngine", "ColorGamut")]
    enum ColorGamut: i32 {
        DisplayP3 = 3i32,
        DolbyHDR = 5i32,
        HDR10 = 4i32,
        P3D65G22 = 6i32,
        Rec2020 = 2i32,
        Rec709 = 1i32,
        sRGB = 0i32,
    }
}
