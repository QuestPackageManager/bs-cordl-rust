use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceComponentGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceComponentGroup")]
    enum InstanceComponentGroup: u32 {
        Default = 1u32,
        DefaultLightProbe = 5u32,
        DefaultLightmap = 9u32,
        DefaultWind = 3u32,
        DefaultWindLightProbe = 7u32,
        DefaultWindLightmap = 11u32,
        LightProbe = 4u32,
        Lightmap = 8u32,
        Wind = 2u32,
    }
}
