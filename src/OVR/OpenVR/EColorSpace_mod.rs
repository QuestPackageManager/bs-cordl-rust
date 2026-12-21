use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EColorSpace")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EColorSpace")]
    enum EColorSpace: i32 {
        Auto = 0i32,
        Gamma = 1i32,
        Linear = 2i32,
    }
}
