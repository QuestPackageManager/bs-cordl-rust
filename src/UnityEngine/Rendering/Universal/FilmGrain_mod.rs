use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+FilmGrain")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "FilmGrain", feature = "UnityEngine+Rendering+Universal+FilmGrain")]
    class FilmGrain: crate::UnityEngine::Rendering::VolumeComponent, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IPostProcessComponent,
        }
        fields {
            pub _cordl_type: __il::Gc<crate::UnityEngine::Rendering::Universal::FilmGrainLookupParameter>,
            pub intensity: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub response: __il::Gc<crate::UnityEngine::Rendering::ClampedFloatParameter>,
            pub texture: __il::Gc<crate::UnityEngine::Rendering::NoInterpTextureParameter>,
        }
        methods {
            inst fn IsActive() -> bool;
            inst fn IsTileCompatible() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
