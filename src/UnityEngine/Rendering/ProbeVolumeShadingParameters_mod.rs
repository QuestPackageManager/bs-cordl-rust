use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeShadingParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeShadingParameters", feature = "UnityEngine+Rendering+ProbeVolumeShadingParameters")]
    struct ProbeVolumeShadingParameters {
        fields {
            pub normalBias: f32,
            pub viewBias: f32,
            pub scaleBiasByMinDistanceBetweenProbes: bool,
            pub samplingNoise: f32,
            pub weight: f32,
            pub leakReductionMode: crate::UnityEngine::Rendering::APVLeakReductionMode,
            pub frameIndexForNoise: i32,
            pub reflNormalizationLowerClamp: f32,
            pub reflNormalizationUpperClamp: f32,
            pub skyOcclusionIntensity: f32,
            pub skyOcclusionShadingDirection: bool,
            pub regionCount: i32,
            pub regionLayerMasks: crate::Unity::Mathematics::uint4,
            pub worldOffset: crate::UnityEngine::Vector3,
        }
    }
}
