use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+MeshVertexAttributes")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "MeshVertexAttributes")]
    enum MeshVertexAttributes: i32 {
        Colors = 8i32,
        None = 0i32,
        Normals = 1i32,
        Tangents = 2i32,
        UVs = 4i32,
    }
}
