use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTextureFormat")]
cordl_type! {
    #[il2cpp("", "OVRTextureFormat")]
    enum OVRTextureFormat: i32 {
        JPEG = 3i32,
        KTX2 = 1i32,
        NONE = 0i32,
        PNG = 2i32,
    }
}
