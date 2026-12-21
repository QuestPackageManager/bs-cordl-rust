use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightBakingOutput")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightBakingOutput", feature = "UnityEngine+LightBakingOutput")]
    struct LightBakingOutput {
        fields {
            pub probeOcclusionLightIndex: i32,
            pub occlusionMaskChannel: i32,
            pub lightmapBakeType: crate::UnityEngine::LightmapBakeType,
            pub mixedLightingMode: crate::UnityEngine::MixedLightingMode,
            pub isBaked: bool,
        }
    }
}
