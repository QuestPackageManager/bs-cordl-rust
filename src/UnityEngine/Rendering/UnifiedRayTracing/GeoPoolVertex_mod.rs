use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeoPoolVertex")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeoPoolVertex", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeoPoolVertex")]
    struct GeoPoolVertex {
        fields {
            pub pos: crate::UnityEngine::Vector3,
            pub uv0: crate::UnityEngine::Vector2,
            pub uv1: crate::UnityEngine::Vector2,
            pub N: crate::UnityEngine::Vector3,
        }
    }
}
