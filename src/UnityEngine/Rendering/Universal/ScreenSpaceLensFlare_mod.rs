use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceLensFlare")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceLensFlare", feature = "UnityEngine+Rendering+Universal+ScreenSpaceLensFlare")]
    class ScreenSpaceLensFlare: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub intensity: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub tintColor: __il::Gc<crate::UnityEngine::Rendering::ColorParameter>,
            pub bloomMip: __il::Gc<crate::UnityEngine::Rendering::ClampedIntParameter>,
            pub firstFlareIntensity: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub secondaryFlareIntensity: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub warpedFlareIntensity: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub warpedFlareScale: __il::Gc<crate::UnityEngine::Rendering::Vector2Parameter>,
            pub samples: __il::Gc<crate::UnityEngine::Rendering::ClampedIntParameter>,
            pub sampleDimmer: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub vignetteEffect: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub startingPosition: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub scale: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub streaksIntensity: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub streaksLength: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub streaksOrientation: __il::Gc<crate::UnityEngine::Rendering::FloatParameter>,
            pub streaksThreshold: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub resolution: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceLensFlareResolutionParameter>,
            pub chromaticAbberationIntensity: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsStreaksActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
