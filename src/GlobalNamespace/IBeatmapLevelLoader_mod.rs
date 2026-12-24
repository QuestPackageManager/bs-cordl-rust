use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatmapLevelLoader")]
cordl_type! {
    #[il2cpp("", "IBeatmapLevelLoader", feature = "IBeatmapLevelLoader")]
    interface IBeatmapLevelLoader, contract = IBeatmapLevelLoader_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(3) fn CheckBeatmapLevelDataExistsAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(4) fn ClearCache();
            virtual(2) fn LoadBeatmapLevelDataAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::LoadBeatmapLevelDataResult>>;
            virtual(0) fn add_levelDownloadingUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate>>);
            virtual(1) fn remove_levelDownloadingUpdateEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate>>);
        }
    }
}
