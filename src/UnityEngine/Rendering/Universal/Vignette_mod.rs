use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Vignette")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Vignette", feature = "UnityEngine+Rendering+Universal+Vignette")]
    class Vignette: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub color: __il::Gc<crate::UnityEngine::Rendering::ColorParameter>,
            pub center: __il::Gc<crate::UnityEngine::Rendering::Vector2Parameter>,
            pub intensity: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub smoothness: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub rounded: __il::Gc<crate::UnityEngine::Rendering::BoolParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
