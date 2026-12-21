use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoader")]
cordl_type! {
    #[il2cpp("", "BeatmapDataLoader", feature = "BeatmapDataLoader")]
    class BeatmapDataLoader: __il::Il2CppObject {
        fields {
            pub _lastUsedBeatmapDataCache: crate::GlobalNamespace::LastUsedBeatmapDataCache,
            pub _refractorDebuggerSettings: __il::Gc<crate::GlobalNamespace::IRefractorDebuggerSettings>,
        }
        methods {
            inst fn ClearLastUsedBeatmapCache();
            inst fn LoadBasicBeatmapDataAsync(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, beatmapKey: crate::GlobalNamespace::BeatmapKey) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo>>>;
            inst fn LoadBasicBeatmapData_IBeatmapLevelData_ByRef0(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo> = "LoadBasicBeatmapData";
            inst fn LoadBasicBeatmapData_Il2CppString1(beatmapJson: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataBasicInfo> = "LoadBasicBeatmapData";
            inst fn LoadBeatmapData(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, beatmapKey: crate::GlobalNamespace::BeatmapKey, startBpm: f32, loadingForDesignatedEnvironment: bool, environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, lightshowEnvironmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            inst fn LoadBeatmapDataAsync(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, beatmapKey: crate::GlobalNamespace::BeatmapKey, startBpm: f32, loadingForDesignatedEnvironment: bool, targetEnvironmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, originalEnvironmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, enableBeatmapDataCaching: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
