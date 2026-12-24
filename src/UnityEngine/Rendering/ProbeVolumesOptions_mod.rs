use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumesOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumesOptions", feature = "UnityEngine+Rendering+ProbeVolumesOptions")]
    class ProbeVolumesOptions: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        fields {
            pub normalBias: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub viewBias: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub scaleBiasWithMinProbeDistance: __il::Gc<crate::UnityEngine::Rendering::BoolParameter>,
            pub samplingNoise: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub animateSamplingNoise: __il::Gc<crate::UnityEngine::Rendering::BoolParameter>,
            pub leakReductionMode: __il::Gc<crate::UnityEngine::Rendering::APVLeakReductionModeParameter>,
            pub minValidDotProductValue: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub occlusionOnlyReflectionNormalization: __il::Gc<crate::UnityEngine::Rendering::BoolParameter>,
            pub intensityMultiplier: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub skyOcclusionIntensityMultiplier: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub worldOffset: __il::Gc<crate::UnityEngine::Rendering::Vector3Parameter>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
