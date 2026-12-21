use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Profiling+ContentStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Profiling", "ContentStatus")]
    enum ContentStatus: i32 {
        Active = 256i32,
        Downloading = 4i32,
        Loading = 64i32,
        None = 0i32,
        Queue = 2i32,
        Released = 16i32,
    }
}
