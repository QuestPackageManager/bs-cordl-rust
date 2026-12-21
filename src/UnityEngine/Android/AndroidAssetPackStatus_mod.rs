use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidAssetPackStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPackStatus")]
    enum AndroidAssetPackStatus: i32 {
        Canceled = 6i32,
        Completed = 4i32,
        Downloading = 2i32,
        Failed = 5i32,
        NotInstalled = 8i32,
        Pending = 1i32,
        Transferring = 3i32,
        Unknown = 0i32,
        WaitingForWifi = 7i32,
    }
}
