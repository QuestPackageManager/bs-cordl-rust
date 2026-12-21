use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileSystemBeatmapLevelData")]
cordl_type! {
    #[il2cpp("", "FileSystemBeatmapLevelData", feature = "FileSystemBeatmapLevelData")]
    class FileSystemBeatmapLevelData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatmapLevelData,
            crate::GlobalNamespace::IFilePathSongAudioClipProvider,
        }
        fields {
            pub _audioClipPath: __il::Gc<__il::Il2CppString>,
            pub _audioDataPath: __il::Gc<__il::Il2CppString>,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _difficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::FileDifficultyBeatmap>>>,
            pub _audioClip: __il::Gc<crate::UnityEngine::AudioClip>,
        }
        methods {
            inst fn ContainsBeatmapData(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> bool;
            inst fn GetAudioDataString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetAudioDataStringAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetBeatmapString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetBeatmapStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetDifficultyBeatmap(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::GlobalNamespace::FileDifficultyBeatmap>;
            inst fn GetLightshowString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetLightshowStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn IBeatmapLevelData_ContainsBeatmapData(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> bool = "IBeatmapLevelData.ContainsBeatmapData";
            inst fn IBeatmapLevelData_GetBeatmapString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString> = "IBeatmapLevelData.GetBeatmapString";
            inst fn IBeatmapLevelData_GetBeatmapStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>> = "IBeatmapLevelData.GetBeatmapStringAsync";
            inst fn IBeatmapLevelData_GetLightshowString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString> = "IBeatmapLevelData.GetLightshowString";
            inst fn IBeatmapLevelData_GetLightshowStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>> = "IBeatmapLevelData.GetLightshowStringAsync";
            ctor fn New(name: __il::Gc<__il::Il2CppString>, audioClipPath: __il::Gc<__il::Il2CppString>, audioDataPath: __il::Gc<__il::Il2CppString>, difficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::FileDifficultyBeatmap>>>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, audioClipPath: __il::Gc<__il::Il2CppString>, audioDataPath: __il::Gc<__il::Il2CppString>, difficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::FileDifficultyBeatmap>>>) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songAudioClipPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_version() -> i32;
        }
    }
}
