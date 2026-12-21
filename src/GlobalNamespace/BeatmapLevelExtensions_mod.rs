use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelExtensions")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelExtensions", feature = "BeatmapLevelExtensions")]
    class BeatmapLevelExtensions: __il::Il2CppObject {
        methods {
            static fn CompareLevelNames(beatmapLevelSo1: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>, beatmapLevelSo2: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>) -> i32;
            static fn CreateBeatmapBasicData(beatmapLevelSo: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>, characteristic: crate::GlobalNamespace::BeatmapCharacteristic, difficultyBeatmap: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmap>, environmentNames: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::EnvironmentName>>, hasEnvironmentNamesList: bool) -> __il::Gc<crate::GlobalNamespace::BeatmapBasicData>;
            static fn CreateCensoredBeatmapBasicData(difficultyBeatmap: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmap>) -> __il::Gc<crate::GlobalNamespace::BeatmapBasicData>;
            static fn CreateColorScheme(idx: i32, colorSchemes: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_ColorScheme>>>) -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            static fn HasBeatSaberContent_BeatmapLevel0(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) -> bool = "HasBeatSaberContent";
            static fn HasBeatSaberContent_BeatmapLevelPack1(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>) -> bool = "HasBeatSaberContent";
            static fn ResolveEnvironmentName(environmentNameIdx: i32, characteristic: crate::GlobalNamespace::BeatmapCharacteristic, environmentNames: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::EnvironmentName>>, hasEnvironmentNamesList: bool) -> crate::GlobalNamespace::EnvironmentName;
            static fn ToCensoredRuntime(beatmapLevelSo: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>, coverSprite: __il::Gc<crate::UnityEngine::Sprite>, censoredLocalizedSongName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            static fn ToRuntime(beatmapLevelSo: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            static fn WithBeatSaberContent(beatmapLevels: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>;
        }
    }
}
