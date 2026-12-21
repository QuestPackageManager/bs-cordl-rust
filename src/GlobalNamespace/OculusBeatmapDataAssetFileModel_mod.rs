use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusBeatmapDataAssetFileModel")]
cordl_type! {
    #[il2cpp("", "OculusBeatmapDataAssetFileModel", feature = "OculusBeatmapDataAssetFileModel")]
    class OculusBeatmapDataAssetFileModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatmapDataAssetFileModel,
            crate::Zenject::ITickable,
        }
        fields {
            pub levelDataAssetDownloadUpdateEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::LevelDataAssetDownloadUpdate>>,
            pub _downloadedAssetBundleFiles: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _assetIdToDownloadingData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u64, __il::Gc<crate::GlobalNamespace::OculusBeatmapDataAssetFileModel_AssetBundleDownloadingData>>>,
            pub _activeDownloadingDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OculusBeatmapDataAssetFileModel_AssetBundleDownloadingData>>>,
            pub _reloadAssetDetailsSemaphoreSlim: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub _assetFileToAssetDetails: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Oculus::Platform::Models::AssetDetails>>>,
            pub _oculusPlatformAdditionalContentModel: __il::Gc<crate::GlobalNamespace::OculusPlatformAdditionalContentModel>,
            pub _lastUpdatedProgressTimeSeconds: f32,
        }
        consts {
            kMaxConcurrentDownloads: i32 = 1i32;
            kMaxTimeoutSecondsBeforeFail: f32 = 15f32;
        }
        types {
            #[cfg(feature = "OculusBeatmapDataAssetFileModel+AssetBundleDownloadingData")]
            pub AssetBundleDownloadingData = crate::GlobalNamespace::OculusBeatmapDataAssetFileModel_AssetBundleDownloadingData;
        }
        methods {
            inst fn CancelDownload(assetId: u64);
            inst fn CancelNotRespondingDownloads(currentTimeSeconds: f32);
            inst fn GetAssetBundleFileForBeatmapLevelAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::GetAssetBundleFileResult>>;
            inst fn GetCurrentTimeSeconds() -> f32;
            inst fn GetDownloadAssetBundleFileAsync(levelId: __il::Gc<__il::Il2CppString>, assetDetails: __il::Gc<crate::Oculus::Platform::Models::AssetDetails>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::GetAssetBundleFileResult>>;
            inst fn HandleAssetFileDownloadUpdate(msg: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadUpdate>>>);
            inst fn HandleAssetFileDownloadUpdateAsync(msg: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadUpdate>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn MarkDownloadCompleted(isError: bool, downloadingData: __il::Gc<crate::GlobalNamespace::OculusBeatmapDataAssetFileModel_AssetBundleDownloadingData>);
            ctor fn New(oculusPlatformAdditionalContentModel: __il::Gc<crate::GlobalNamespace::OculusPlatformAdditionalContentModel>);
            inst fn NotifyRecentlyRequestedDownloads(currentTimeSeconds: f32);
            inst fn ReloadAssetDetailsForAllLevelsAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn RemoveFromDownloadingDataStructures(assetId: u64) -> bool;
            inst fn StartMostRecentlyRequestedDownload(currentTimeSeconds: f32);
            inst fn Tick();
            inst fn TryDeleteAssetBundleFileForBeatmapLevelAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn _ctor(oculusPlatformAdditionalContentModel: __il::Gc<crate::GlobalNamespace::OculusPlatformAdditionalContentModel>) = ".ctor";
            inst fn add_levelDataAssetDownloadUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::LevelDataAssetDownloadUpdate>>);
            inst fn remove_levelDataAssetDownloadUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::LevelDataAssetDownloadUpdate>>);
        }
    }
}
#[cfg(feature = "cordl_class_OculusBeatmapDataAssetFileModel+AssetBundleDownloadingData")]
cordl_type! {
    #[il2cpp("", "OculusBeatmapDataAssetFileModel/AssetBundleDownloadingData", feature = "OculusBeatmapDataAssetFileModel+AssetBundleDownloadingData")]
    class OculusBeatmapDataAssetFileModel_AssetBundleDownloadingData: __il::Il2CppObject {
        fields {
            pub assetId: u64,
            pub levelId: __il::Gc<__il::Il2CppString>,
            pub assetBundlePath: __il::Gc<__il::Il2CppString>,
            pub downloadAssetBundleFileTCS: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<crate::GlobalNamespace::GetAssetBundleFileResult>>,
            pub isStartedDownloading: bool,
            pub bytesTransferred: u32,
            pub bytesTotal: u32,
            pub lastRequestedTimeSeconds: f32,
            pub lastUpdatedTimeSeconds: f32,
            pub lastNotifiedTimeSeconds: f32,
            pub downloadingState: crate::GlobalNamespace::LevelDataAssetDownloadUpdate_AssetDownloadingState,
        }
        methods {
            inst fn GetLevelDataAssetDownloadUpdate() -> crate::GlobalNamespace::LevelDataAssetDownloadUpdate;
            ctor fn New(assetId: u64, levelId: __il::Gc<__il::Il2CppString>, assetBundlePath: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken);
            inst fn _ctor(assetId: u64, levelId: __il::Gc<__il::Il2CppString>, assetBundlePath: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) = ".ctor";
            inst fn get_debugInfo() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
