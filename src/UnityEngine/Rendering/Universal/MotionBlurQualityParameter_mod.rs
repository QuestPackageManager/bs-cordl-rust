use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+MotionBlurQualityParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "MotionBlurQualityParameter", feature = "UnityEngine+Rendering+Universal+MotionBlurQualityParameter")]
    class MotionBlurQualityParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::MotionBlurQuality> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::MotionBlurQuality, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::MotionBlurQuality, overrideState: bool) = ".ctor";
        }
    }
}
