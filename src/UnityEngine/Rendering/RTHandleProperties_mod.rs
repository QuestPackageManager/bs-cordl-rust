use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RTHandleProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RTHandleProperties", feature = "UnityEngine+Rendering+RTHandleProperties")]
    struct RTHandleProperties {
        fields {
            pub previousViewportSize: crate::UnityEngine::Vector2Int,
            pub previousRenderTargetSize: crate::UnityEngine::Vector2Int,
            pub currentViewportSize: crate::UnityEngine::Vector2Int,
            pub currentRenderTargetSize: crate::UnityEngine::Vector2Int,
            pub rtHandleScale: crate::UnityEngine::Vector4,
        }
    }
}
