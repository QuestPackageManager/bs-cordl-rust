use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LightProbeUsage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LightProbeUsage")]
    enum LightProbeUsage: i32 {
        BlendProbes = 1i32,
        CustomProvided = 4i32,
        Off = 0i32,
        UseProxyVolume = 2i32,
    }
}
