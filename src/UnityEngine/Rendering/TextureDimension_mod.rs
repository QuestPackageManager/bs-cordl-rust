use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TextureDimension")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TextureDimension")]
    enum TextureDimension: i32 {
        Any = 1i32,
        Cube = 4i32,
        CubeArray = 6i32,
        None = 0i32,
        Tex2D = 2i32,
        Tex2DArray = 5i32,
        Tex3D = 3i32,
        Unknown = -1i32,
    }
}
