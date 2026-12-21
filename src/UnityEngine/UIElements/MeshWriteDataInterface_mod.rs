use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshWriteDataInterface")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshWriteDataInterface", feature = "UnityEngine+UIElements+MeshWriteDataInterface")]
    struct MeshWriteDataInterface {
        fields {
            pub vertices: crate::System::IntPtr,
            pub indices: crate::System::IntPtr,
            pub vertexCount: i32,
            pub indexCount: i32,
        }
    }
}
