use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshSyncState")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "MeshSyncState")]
    enum MeshSyncState: i32 {
        InSync = 3i32,
        InstanceIDMismatch = 1i32,
        Lightmap = 2i32,
        NeedsRebuild = 4i32,
        Null = 0i32,
    }
}
