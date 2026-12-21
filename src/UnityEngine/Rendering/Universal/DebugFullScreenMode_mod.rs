use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugFullScreenMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugFullScreenMode")]
    enum DebugFullScreenMode: i32 {
        AdditionalLightsCookieAtlas = 5i32,
        AdditionalLightsShadowMap = 3i32,
        Depth = 1i32,
        MainLightShadowMap = 4i32,
        MotionVector = 2i32,
        None = 0i32,
        ReflectionProbeAtlas = 6i32,
        STP = 7i32,
    }
}
