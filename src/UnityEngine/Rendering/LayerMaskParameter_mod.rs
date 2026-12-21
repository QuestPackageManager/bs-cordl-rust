use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LayerMaskParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LayerMaskParameter", feature = "UnityEngine+Rendering+LayerMaskParameter")]
    class LayerMaskParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::LayerMask> {
        methods {
            ctor fn New(value: crate::UnityEngine::LayerMask, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::LayerMask, overrideState: bool) = ".ctor";
        }
    }
}
