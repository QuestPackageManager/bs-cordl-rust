use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Tonemapping")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Tonemapping", feature = "UnityEngine+Rendering+Universal+Tonemapping")]
    class Tonemapping: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub mode: __il::Gc<crate::UnityEngine::Rendering::Universal::TonemappingModeParameter>,
            pub neutralHDRRangeReductionMode: __il::Gc<crate::UnityEngine::Rendering::Universal::NeutralRangeReductionModeParameter>,
            pub acesPreset: __il::Gc<crate::UnityEngine::Rendering::Universal::HDRACESPresetParameter>,
            pub hueShiftAmount: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub detectPaperWhite: __il::Gc<crate::UnityEngine::Rendering::BoolParameter>,
            pub paperWhite: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub detectBrightnessLimits: __il::Gc<crate::UnityEngine::Rendering::BoolParameter>,
            pub minNits: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub maxNits: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
