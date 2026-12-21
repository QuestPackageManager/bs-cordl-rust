use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_VertexDataUpdateFlags")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_VertexDataUpdateFlags")]
    enum TMP_VertexDataUpdateFlags: i32 {
        All = 255i32,
        Colors32 = 16i32,
        None = 0i32,
        Uv0 = 2i32,
        Uv2 = 4i32,
        Uv4 = 8i32,
        Vertices = 1i32,
    }
}
