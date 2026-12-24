use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Bloom")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Bloom", feature = "UnityEngine+Rendering+Universal+Bloom")]
    class Bloom: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub skipIterations: __il::Gc<crate::UnityEngine::Rendering::ClampedIntParameter>,
            pub threshold: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub intensity: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub scatter: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub clamp: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub tint: __il::Gc<crate::UnityEngine::Rendering::ColorParameter>,
            pub highQualityFiltering: __il::Gc<crate::UnityEngine::Rendering::BoolParameter>,
            pub filter: __il::Gc<crate::UnityEngine::Rendering::Universal::BloomFilterModeParameter>,
            pub downscale: __il::Gc<crate::UnityEngine::Rendering::Universal::DownscaleParameter>,
            pub maxIterations: __il::Gc<crate::UnityEngine::Rendering::ClampedIntParameter>,
            pub dirtTexture: __il::Gc<crate::UnityEngine::Rendering::TextureParameter>,
            pub dirtIntensity: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
