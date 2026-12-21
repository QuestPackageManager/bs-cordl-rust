use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+BloomFilterModeParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "BloomFilterModeParameter", feature = "UnityEngine+Rendering+Universal+BloomFilterModeParameter")]
    class BloomFilterModeParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::BloomFilterMode> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::BloomFilterMode, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::BloomFilterMode, overrideState: bool) = ".ctor";
        }
    }
}
