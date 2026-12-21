use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTextureQualityFiltering")]
cordl_type! {
    #[il2cpp("", "OVRTextureQualityFiltering")]
    enum OVRTextureQualityFiltering: i32 {
        Aniso16x = 5i32,
        Aniso2x = 2i32,
        Aniso4x = 3i32,
        Aniso8x = 4i32,
        Bilinear = 0i32,
        None = -1i32,
        Trilinear = 1i32,
    }
}
