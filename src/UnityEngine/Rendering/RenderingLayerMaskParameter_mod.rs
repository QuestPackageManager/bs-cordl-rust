use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderingLayerMaskParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderingLayerMaskParameter", feature = "UnityEngine+Rendering+RenderingLayerMaskParameter")]
    class RenderingLayerMaskParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::RenderingLayerMask> {
        methods {
            ctor fn New(value: crate::UnityEngine::RenderingLayerMask, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::RenderingLayerMask, overrideState: bool) = ".ctor";
        }
    }
}
