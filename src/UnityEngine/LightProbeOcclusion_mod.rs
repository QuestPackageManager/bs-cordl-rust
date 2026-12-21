use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbeOcclusion", feature = "UnityEngine+LightProbeOcclusion")]
    struct LightProbeOcclusion {
        fields {
            pub m_ProbeOcclusionLightIndex: crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer,
            pub m_Occlusion: crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer,
            pub m_OcclusionMaskChannel: crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer")]
            pub _m_OcclusionMaskChannel_e__FixedBuffer = crate::UnityEngine::LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
            pub _m_Occlusion_e__FixedBuffer = crate::UnityEngine::LightProbeOcclusion__m_Occlusion_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer")]
            pub _m_ProbeOcclusionLightIndex_e__FixedBuffer = crate::UnityEngine::LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbeOcclusion/<m_OcclusionMaskChannel>e__FixedBuffer", feature = "UnityEngine+LightProbeOcclusion+_m_OcclusionMaskChannel_e__FixedBuffer")]
    struct LightProbeOcclusion__m_OcclusionMaskChannel_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i8,
            __cordl_padding: crate::__cordl::Padding<3, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbeOcclusion/<m_Occlusion>e__FixedBuffer", feature = "UnityEngine+LightProbeOcclusion+_m_Occlusion_e__FixedBuffer")]
    struct LightProbeOcclusion__m_Occlusion_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<12, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbeOcclusion/<m_ProbeOcclusionLightIndex>e__FixedBuffer", feature = "UnityEngine+LightProbeOcclusion+_m_ProbeOcclusionLightIndex_e__FixedBuffer")]
    struct LightProbeOcclusion__m_ProbeOcclusionLightIndex_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<12, u8>,
        }
    }
}
