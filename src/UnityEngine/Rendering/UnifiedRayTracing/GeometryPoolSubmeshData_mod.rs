use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolSubmeshData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPoolSubmeshData", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolSubmeshData")]
    struct GeometryPoolSubmeshData {
        fields {
            pub submeshIndex: i32,
            pub material: __il::Gc<crate::UnityEngine::Material>,
        }
    }
}
