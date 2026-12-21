use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelLoader")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelLoader", feature = "BeatmapLevelLoader")]
    class BeatmapLevelLoader: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatmapLevelLoader,
            crate::System::IDisposable,
        }
        fields {
            pub levelDownloadingUpdateEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate>>,
            pub _loadedBeatmapLevelDataCache: __il::Gc<crate::BGLib::DotnetExtension::Collections::LRUCache_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>,
            pub _beatmapLevelDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapLevelDataLoader>,
            pub _beatmapDataAssetFileModel: __il::Gc<crate::GlobalNamespace::IBeatmapDataAssetFileModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
        }
        types {
            #[cfg(feature = "BeatmapLevelLoader+InitData")]
            pub InitData = crate::GlobalNamespace::BeatmapLevelLoader_InitData;
            #[cfg(feature = "BeatmapLevelLoader+LevelDownloadingUpdate")]
            pub LevelDownloadingUpdate = crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate;
        }
        methods {
            inst fn CheckBeatmapLevelDataExistsAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn CheckBeatmapLevelDataFromAssetBundleExistsAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn CheckBeatmapLevelDataFromCustomLevels(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) -> bool;
            inst fn ClearCache();
            inst fn Dispose();
            inst fn DownloadAssetBundleAndGetPath(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::GetAssetBundleFileResult>>;
            inst fn HandleItemWillBeRemovedFromCache(beatmapLevelId: __il::Gc<__il::Il2CppString>, beatmapLevel: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>);
            inst fn HandleLevelDataAssetDownloadUpdate(update: crate::GlobalNamespace::LevelDataAssetDownloadUpdate);
            inst fn LoadBeatmapLevelDataAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::LoadBeatmapLevelDataResult>>;
            inst fn LoadBeatmapLevelDataFromAssetBundle(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>;
            inst fn LoadBeatmapLevelDataFromCustomLevels(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) -> __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>;
            ctor fn New(beatmapLevelDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapLevelDataLoader>, beatmapDataAssetFileModel: __il::Gc<crate::GlobalNamespace::IBeatmapDataAssetFileModel>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, initData: __il::Gc<crate::GlobalNamespace::BeatmapLevelLoader_InitData>);
            inst fn _ctor(beatmapLevelDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapLevelDataLoader>, beatmapDataAssetFileModel: __il::Gc<crate::GlobalNamespace::IBeatmapDataAssetFileModel>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, initData: __il::Gc<crate::GlobalNamespace::BeatmapLevelLoader_InitData>) = ".ctor";
            inst fn add_levelDownloadingUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate>>);
            inst fn get_cachedLoadRequestCount() -> i32;
            inst fn remove_levelDownloadingUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate>>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelLoader+InitData")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelLoader/InitData", feature = "BeatmapLevelLoader+InitData")]
    class BeatmapLevelLoader_InitData: __il::Il2CppObject {
        fields {
            pub maxCachedBeatmapLevels: i32,
        }
        methods {
            ctor fn New(maxCachedBeatmapLevels: i32);
            inst fn _ctor(maxCachedBeatmapLevels: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelLoader+LevelDownloadingUpdate")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelLoader/LevelDownloadingUpdate", feature = "BeatmapLevelLoader+LevelDownloadingUpdate")]
    struct BeatmapLevelLoader_LevelDownloadingUpdate {
        fields {
            pub levelID: __il::Gc<__il::Il2CppString>,
            pub progress: f32,
            pub downloadingState: crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate_DownloadingState,
        }
        types {
            #[cfg(feature = "BeatmapLevelLoader+LevelDownloadingUpdate+DownloadingState")]
            pub DownloadingState = crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate_DownloadingState;
        }
        methods {
            inst fn _ctor(levelID: __il::Gc<__il::Il2CppString>, progress: f32, downloadingState: crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate_DownloadingState) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelLoader+LevelDownloadingUpdate+DownloadingState")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelLoader/LevelDownloadingUpdate/DownloadingState")]
    enum BeatmapLevelLoader_LevelDownloadingUpdate_DownloadingState: i32 {
        Completed = 2i32,
        Downloading = 1i32,
        PreparingToDownload = 0i32,
    }
}
