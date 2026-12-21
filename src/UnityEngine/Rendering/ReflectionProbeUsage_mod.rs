use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ReflectionProbeUsage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ReflectionProbeUsage")]
    enum ReflectionProbeUsage: i32 {
        BlendProbes = 1i32,
        BlendProbesAndSkybox = 2i32,
        Off = 0i32,
        Simple = 3i32,
    }
}
