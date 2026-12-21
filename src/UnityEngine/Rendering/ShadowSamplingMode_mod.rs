use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShadowSamplingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShadowSamplingMode")]
    enum ShadowSamplingMode: i32 {
        CompareDepths = 0i32,
        None = 2i32,
        RawDepth = 1i32,
    }
}
