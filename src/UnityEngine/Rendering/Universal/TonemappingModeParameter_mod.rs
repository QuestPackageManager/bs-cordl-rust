use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TonemappingModeParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TonemappingModeParameter", feature = "UnityEngine+Rendering+Universal+TonemappingModeParameter")]
    class TonemappingModeParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::TonemappingMode> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::TonemappingMode, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::TonemappingMode, overrideState: bool) = ".ctor";
        }
    }
}
