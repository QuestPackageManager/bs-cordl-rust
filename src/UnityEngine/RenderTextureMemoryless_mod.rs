use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderTextureMemoryless")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderTextureMemoryless")]
    enum RenderTextureMemoryless: i32 {
        Color = 1i32,
        Depth = 2i32,
        MSAA = 4i32,
        None = 0i32,
    }
}
