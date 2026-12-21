use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchFilterSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchFilterSettings", feature = "UnityEngine+Rendering+BatchFilterSettings")]
    struct BatchFilterSettings {
        fields {
            pub renderingLayerMask: u32,
            pub rendererPriority: i32,
            pub m_sceneCullingMask: u64,
            pub layer: u8,
            pub m_batchLayer: u8,
            pub m_motionMode: u8,
            pub m_shadowMode: u8,
            pub m_receiveShadows: u8,
            pub m_staticShadowCaster: u8,
            pub m_allDepthSorted: u8,
            pub m_isSceneCullingMaskSet: u8,
        }
        methods {
            inst fn set_allDepthSorted(value: bool);
            inst fn set_batchLayer(value: u8);
            inst fn set_motionMode(value: crate::UnityEngine::MotionVectorGenerationMode);
            inst fn set_receiveShadows(value: bool);
            inst fn set_shadowCastingMode(value: crate::UnityEngine::Rendering::ShadowCastingMode);
            inst fn set_staticShadowCaster(value: bool);
        }
    }
}
