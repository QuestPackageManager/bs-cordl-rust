use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PunctualLightData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PunctualLightData", feature = "UnityEngine+Rendering+Universal+PunctualLightData")]
    struct PunctualLightData {
        fields {
            pub wsPos: crate::UnityEngine::Vector3,
            pub radius: f32,
            pub color: crate::UnityEngine::Vector4,
            pub attenuation: crate::UnityEngine::Vector4,
            pub spotDirection: crate::UnityEngine::Vector3,
            pub flags: i32,
            pub occlusionProbeInfo: crate::UnityEngine::Vector4,
            pub layerMask: u32,
        }
    }
}
