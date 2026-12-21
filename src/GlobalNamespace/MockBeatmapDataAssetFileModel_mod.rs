use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockBeatmapDataAssetFileModel")]
cordl_type! {
    #[il2cpp("", "MockBeatmapDataAssetFileModel", feature = "MockBeatmapDataAssetFileModel")]
    class MockBeatmapDataAssetFileModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatmapDataAssetFileModel,
        }
        fields {
            pub levelDataAssetDownloadUpdateEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::LevelDataAssetDownloadUpdate>>,
        }
        consts {
            kAssetsDir: &'static str = "BeatmapDataAssets";
        }
        methods {
            inst fn GetAssetBundleFileForBeatmapLevelAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::GetAssetBundleFileResult>>;
            ctor fn New();
            inst fn TryDeleteAssetBundleFileForBeatmapLevelAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn _ctor() = ".ctor";
            inst fn add_levelDataAssetDownloadUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::LevelDataAssetDownloadUpdate>>);
            inst fn remove_levelDataAssetDownloadUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::LevelDataAssetDownloadUpdate>>);
        }
    }
}
