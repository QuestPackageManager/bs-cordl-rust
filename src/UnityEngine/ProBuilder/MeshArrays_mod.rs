use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshArrays")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "MeshArrays")]
    enum MeshArrays: i32 {
        Position = 1i32,
        Texture0 = 2i32,
        Lightmap = 4i32,
        Texture2 = 8i32,
        Texture3 = 16i32,
        Color = 32i32,
        Normal = 64i32,
        Tangent = 128i32,
        All = 255i32,
        ;
        Texture1 = Lightmap,
    }
}
