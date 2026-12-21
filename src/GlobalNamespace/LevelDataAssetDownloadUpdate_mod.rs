use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelDataAssetDownloadUpdate")]
cordl_type! {
    #[il2cpp("", "LevelDataAssetDownloadUpdate", feature = "LevelDataAssetDownloadUpdate")]
    struct LevelDataAssetDownloadUpdate {
        fields {
            pub levelID: __il::Gc<__il::Il2CppString>,
            pub bytesTotal: u32,
            pub bytesTransferred: u32,
            pub assetDownloadingState: crate::GlobalNamespace::LevelDataAssetDownloadUpdate_AssetDownloadingState,
        }
        types {
            #[cfg(feature = "LevelDataAssetDownloadUpdate+AssetDownloadingState")]
            pub AssetDownloadingState = crate::GlobalNamespace::LevelDataAssetDownloadUpdate_AssetDownloadingState;
        }
        methods {
            inst fn _ctor(levelID: __il::Gc<__il::Il2CppString>, bytesTotal: u32, bytesTransferred: u32, assetDownloadingState: crate::GlobalNamespace::LevelDataAssetDownloadUpdate_AssetDownloadingState) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LevelDataAssetDownloadUpdate+AssetDownloadingState")]
cordl_type! {
    #[il2cpp("", "LevelDataAssetDownloadUpdate/AssetDownloadingState")]
    enum LevelDataAssetDownloadUpdate_AssetDownloadingState: i32 {
        Completed = 2i32,
        Downloading = 1i32,
        PreparingToDownload = 0i32,
    }
}
