use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidAssetPackError")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPackError")]
    enum AndroidAssetPackError: i32 {
        AccessDenied = -7i32,
        ApiNotAvailable = -5i32,
        AppNotOwned = -13i32,
        AppUnavailable = -1i32,
        DownloadNotFound = -4i32,
        InsufficientStorage = -10i32,
        InternalError = -100i32,
        InvalidRequest = -3i32,
        NetworkError = -6i32,
        NetworkUnrestricted = -12i32,
        NoError = 0i32,
        PackUnavailable = -2i32,
        PlayStoreNotFound = -11i32,
    }
}
