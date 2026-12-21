use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+SelectMode")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SelectMode")]
    enum SelectMode: i32 {
        Any = 255i32,
        Edge = 2i32,
        Face = 4i32,
        InputTool = 64i32,
        None = 0i32,
        TextureEdge = 16i32,
        TextureFace = 32i32,
        TextureVertex = 8i32,
        Vertex = 1i32,
    }
}
