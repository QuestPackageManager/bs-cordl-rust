use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CustomRenderTexture")]
cordl_type! {
    #[il2cpp("UnityEngine", "CustomRenderTexture", feature = "UnityEngine+CustomRenderTexture")]
    class CustomRenderTexture: crate::UnityEngine::RenderTexture, marker = UnityObject {}
}
