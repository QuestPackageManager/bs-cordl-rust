use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PerObjectData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PerObjectData")]
    enum PerObjectData: i32 {
        LightData = 16i32,
        LightIndices = 64i32,
        LightProbe = 1i32,
        LightProbeProxyVolume = 4i32,
        Lightmaps = 8i32,
        MotionVectors = 32i32,
        None = 0i32,
        OcclusionProbe = 256i32,
        OcclusionProbeProxyVolume = 512i32,
        ReflectionProbeData = 128i32,
        ReflectionProbes = 2i32,
        ShadowMask = 1024i32,
    }
}
