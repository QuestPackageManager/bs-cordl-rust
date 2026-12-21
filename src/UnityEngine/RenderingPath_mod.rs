use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderingPath")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderingPath")]
    enum RenderingPath: i32 {
        DeferredLighting = 2i32,
        DeferredShading = 3i32,
        Forward = 1i32,
        UsePlayerSettings = -1i32,
        VertexLit = 0i32,
    }
}
