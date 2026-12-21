use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRScreenshotType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRScreenshotType")]
    enum EVRScreenshotType: i32 {
        Cubemap = 3i32,
        Mono = 1i32,
        MonoPanorama = 4i32,
        None = 0i32,
        Stereo = 2i32,
        StereoPanorama = 5i32,
    }
}
