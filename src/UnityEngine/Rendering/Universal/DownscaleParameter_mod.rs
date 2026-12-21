use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DownscaleParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DownscaleParameter", feature = "UnityEngine+Rendering+Universal+DownscaleParameter")]
    class DownscaleParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::BloomDownscaleMode> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::BloomDownscaleMode, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::BloomDownscaleMode, overrideState: bool) = ".ctor";
        }
    }
}
