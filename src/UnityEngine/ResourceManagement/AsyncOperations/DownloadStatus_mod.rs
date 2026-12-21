use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+DownloadStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "DownloadStatus", feature = "UnityEngine+ResourceManagement+AsyncOperations+DownloadStatus")]
    struct DownloadStatus {
        fields {
            pub TotalBytes: i64,
            pub DownloadedBytes: i64,
            pub IsDone: bool,
        }
        methods {
            inst fn get_Percent() -> f32;
        }
    }
}
