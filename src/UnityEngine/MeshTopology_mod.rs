use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MeshTopology")]
cordl_type! {
    #[il2cpp("UnityEngine", "MeshTopology")]
    enum MeshTopology: i32 {
        LineStrip = 4i32,
        Lines = 3i32,
        Points = 5i32,
        Quads = 2i32,
        Triangles = 0i32,
    }
}
