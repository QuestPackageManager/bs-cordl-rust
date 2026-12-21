use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+HDRACESPresetParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "HDRACESPresetParameter", feature = "UnityEngine+Rendering+Universal+HDRACESPresetParameter")]
    class HDRACESPresetParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::HDRACESPreset> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::HDRACESPreset, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::HDRACESPreset, overrideState: bool) = ".ctor";
        }
    }
}
