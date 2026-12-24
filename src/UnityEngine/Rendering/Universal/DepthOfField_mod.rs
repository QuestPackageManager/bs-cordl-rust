use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DepthOfField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DepthOfField", feature = "UnityEngine+Rendering+Universal+DepthOfField")]
    class DepthOfField: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub mode: __il::Gc<crate::UnityEngine::Rendering::Universal::DepthOfFieldModeParameter>,
            pub gaussianStart: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub gaussianEnd: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub gaussianMaxRadius: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub highQualitySampling: __il::Gc<crate::UnityEngine::Rendering::BoolParameter>,
            pub focusDistance: __il::Gc<crate::UnityEngine::Rendering::MinFloatParameter>,
            pub aperture: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub focalLength: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub bladeCount: __il::Gc<crate::UnityEngine::Rendering::ClampedIntParameter>,
            pub bladeCurvature: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub bladeRotation: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
