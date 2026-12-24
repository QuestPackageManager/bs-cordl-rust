use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatmapDataAssetFileModel")]
cordl_type! {
    #[il2cpp("", "IBeatmapDataAssetFileModel", feature = "IBeatmapDataAssetFileModel")]
    interface IBeatmapDataAssetFileModel, contract = IBeatmapDataAssetFileModel_Methods {
        methods {
            virtual(2) fn GetAssetBundleFileForBeatmapLevelAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::GetAssetBundleFileResult>>;
            virtual(3) fn TryDeleteAssetBundleFileForBeatmapLevelAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(0) fn add_levelDataAssetDownloadUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::LevelDataAssetDownloadUpdate>>);
            virtual(1) fn remove_levelDataAssetDownloadUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::LevelDataAssetDownloadUpdate>>);
        }
    }
}
