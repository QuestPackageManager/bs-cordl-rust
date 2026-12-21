use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DepthOfFieldModeParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DepthOfFieldModeParameter", feature = "UnityEngine+Rendering+Universal+DepthOfFieldModeParameter")]
    class DepthOfFieldModeParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::DepthOfFieldMode> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::DepthOfFieldMode, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::DepthOfFieldMode, overrideState: bool) = ".ctor";
        }
    }
}
