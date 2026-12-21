use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPoolDesc", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolDesc")]
    struct GeometryPoolDesc {
        fields {
            pub vertexPoolByteSize: i32,
            pub indexPoolByteSize: i32,
            pub meshChunkTablesByteSize: i32,
        }
        methods {
            static fn NewDefault() -> crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolDesc;
        }
    }
}
