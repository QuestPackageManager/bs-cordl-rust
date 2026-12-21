use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidAssetPackInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPackInfo", feature = "UnityEngine+Android+AndroidAssetPackInfo")]
    class AndroidAssetPackInfo: __il::Il2CppObject {
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _status_k__BackingField: crate::UnityEngine::Android::AndroidAssetPackStatus,
            pub _size_k__BackingField: u64,
            pub _bytesDownloaded_k__BackingField: u64,
            pub _transferProgress_k__BackingField: f32,
            pub _error_k__BackingField: crate::UnityEngine::Android::AndroidAssetPackError,
        }
        methods {
            static fn DownloadInProgress(status: crate::UnityEngine::Android::AndroidAssetPackStatus) -> bool;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, status: crate::UnityEngine::Android::AndroidAssetPackStatus, _cordl_size: u64, bytesDownloaded: u64, transferProgress: f32, error: crate::UnityEngine::Android::AndroidAssetPackError);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, status: crate::UnityEngine::Android::AndroidAssetPackStatus, _cordl_size: u64, bytesDownloaded: u64, transferProgress: f32, error: crate::UnityEngine::Android::AndroidAssetPackError) = ".ctor";
        }
    }
}
