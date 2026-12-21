use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+VertexBufferChunk")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "VertexBufferChunk", feature = "UnityEngine+Rendering+UnifiedRayTracing+VertexBufferChunk")]
    struct VertexBufferChunk {
        fields {
            pub vertices: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub verticesStartOffset: i32,
            pub vertexCount: u32,
            pub vertexStride: u32,
            pub baseVertex: i32,
        }
    }
}
