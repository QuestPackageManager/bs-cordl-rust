use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+DefaultFormat")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "DefaultFormat")]
    enum DefaultFormat: i32 {
        DepthStencil = 2i32,
        HDR = 1i32,
        LDR = 0i32,
        Shadow = 3i32,
        Video = 4i32,
    }
}
