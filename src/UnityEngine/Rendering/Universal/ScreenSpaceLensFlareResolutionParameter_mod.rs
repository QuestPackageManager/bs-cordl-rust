use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceLensFlareResolutionParameter"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceLensFlareResolutionParameter", feature = "UnityEngine+Rendering+Universal+ScreenSpaceLensFlareResolutionParameter")]
    class ScreenSpaceLensFlareResolutionParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::ScreenSpaceLensFlareResolution> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::ScreenSpaceLensFlareResolution, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::ScreenSpaceLensFlareResolution, overrideState: bool) = ".ctor";
        }
    }
}
