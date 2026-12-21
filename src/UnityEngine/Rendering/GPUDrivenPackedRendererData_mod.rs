use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenPackedRendererData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenPackedRendererData", feature = "UnityEngine+Rendering+GPUDrivenPackedRendererData")]
    struct GPUDrivenPackedRendererData {
        fields {
            pub data: u32,
        }
        methods {
            inst fn _ctor() = ".ctor";
            inst fn get_hasTree() -> bool;
            inst fn get_isPartOfStaticBatch() -> bool;
            inst fn get_lightProbeUsage() -> crate::UnityEngine::Rendering::LightProbeUsage;
            inst fn get_lodMask() -> u8;
            inst fn get_motionVecGenMode() -> crate::UnityEngine::MotionVectorGenerationMode;
            inst fn get_shadowCastingMode() -> crate::UnityEngine::Rendering::ShadowCastingMode;
            inst fn get_smallMeshCulling() -> bool;
            inst fn get_staticShadowCaster() -> bool;
        }
    }
}
