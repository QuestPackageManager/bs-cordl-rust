use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+MotionBlurModeParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "MotionBlurModeParameter", feature = "UnityEngine+Rendering+Universal+MotionBlurModeParameter")]
    class MotionBlurModeParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::MotionBlurMode> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::MotionBlurMode, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::MotionBlurMode, overrideState: bool) = ".ctor";
        }
    }
}
