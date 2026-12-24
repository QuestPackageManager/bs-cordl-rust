use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ColorAdjustments")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ColorAdjustments", feature = "UnityEngine+Rendering+Universal+ColorAdjustments")]
    class ColorAdjustments: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub postExposure: __il::Gc<crate::UnityEngine::Rendering::FloatParameter>,
            pub contrast: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub colorFilter: __il::Gc<crate::UnityEngine::Rendering::ColorParameter>,
            pub hueShift: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub saturation: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
