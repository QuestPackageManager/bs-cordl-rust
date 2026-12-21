use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+FilmGrainLookupParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "FilmGrainLookupParameter", feature = "UnityEngine+Rendering+Universal+FilmGrainLookupParameter")]
    class FilmGrainLookupParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::FilmGrainLookup> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::FilmGrainLookup, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::FilmGrainLookup, overrideState: bool) = ".ctor";
        }
    }
}
