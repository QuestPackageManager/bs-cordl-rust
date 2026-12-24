use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+MotionBlur")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "MotionBlur", feature = "UnityEngine+Rendering+Universal+MotionBlur")]
    class MotionBlur: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub mode: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionBlurModeParameter>,
            pub quality: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionBlurQualityParameter>,
            pub intensity: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub clamp: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
