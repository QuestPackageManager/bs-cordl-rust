use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelDataSO")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelDataSO", feature = "BeatmapLevelDataSO")]
    class BeatmapLevelDataSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IAssetSongAudioClipProvider,
            crate::GlobalNamespace::IBeatmapLevelData,
        }
        fields {
            pub _version: i32,
            pub _audioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _audioDataAsset: __il::Gc<crate::UnityEngine::TextAsset>,
            pub _difficultyBeatmapSets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmapSet>>>,
        }
        types {
            #[cfg(feature = "BeatmapLevelDataSO+DifficultyBeatmap")]
            pub DifficultyBeatmap = crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmap;
            #[cfg(feature = "BeatmapLevelDataSO+DifficultyBeatmapSet")]
            pub DifficultyBeatmapSet = crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmapSet;
        }
        methods {
            inst fn ContainsBeatmapData(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> bool;
            inst fn GetAudioDataString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetAudioDataStringAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetBeatmapString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetBeatmapStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetDifficultyBeatmap(beatmapKey: crate::GlobalNamespace::BeatmapKey) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmap>;
            inst fn GetDifficultyBeatmapSet(beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmapSet>;
            inst fn GetLightshowString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetLightshowStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn IBeatmapLevelData_ContainsBeatmapData(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> bool = "IBeatmapLevelData.ContainsBeatmapData";
            inst fn IBeatmapLevelData_GetBeatmapString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString> = "IBeatmapLevelData.GetBeatmapString";
            inst fn IBeatmapLevelData_GetBeatmapStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>> = "IBeatmapLevelData.GetBeatmapStringAsync";
            inst fn IBeatmapLevelData_GetLightshowString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString> = "IBeatmapLevelData.GetLightshowString";
            inst fn IBeatmapLevelData_GetLightshowStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>> = "IBeatmapLevelData.GetLightshowStringAsync";
            inst fn IBeatmapLevelData_get_name() -> __il::Gc<__il::Il2CppString> = "IBeatmapLevelData.get_name";
            inst fn IncrementVersion();
            ctor fn New();
            inst fn SetAudioClip(audioClip: __il::Gc<crate::UnityEngine::AudioClip>);
            inst fn SetDifficultyBeatmapSets(difficultyBeatmapSets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmapSet>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_audioDataAsset() -> __il::Gc<crate::UnityEngine::TextAsset>;
            inst fn get_difficultyBeatmapSets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmapSet>>>;
            inst fn get_songAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            inst fn get_version() -> i32;
            inst fn set_audioDataAsset(value: __il::Gc<crate::UnityEngine::TextAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelDataSO+DifficultyBeatmap")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelDataSO/DifficultyBeatmap", feature = "BeatmapLevelDataSO+DifficultyBeatmap")]
    class BeatmapLevelDataSO_DifficultyBeatmap: __il::Il2CppObject {
        fields {
            pub _difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _beatmapAsset: __il::Gc<crate::UnityEngine::TextAsset>,
            pub _lightshowAsset: __il::Gc<crate::UnityEngine::TextAsset>,
        }
        methods {
            inst fn GetBeatmapString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetBeatmapStringAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetLightshowString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetLightshowStringAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New_BeatmapDifficulty_TextAsset0(difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapAsset: __il::Gc<crate::UnityEngine::TextAsset>);
            ctor fn New_TextAsset1(difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapAsset: __il::Gc<crate::UnityEngine::TextAsset>, lightshowAsset: __il::Gc<crate::UnityEngine::TextAsset>);
            inst fn _ctor_BeatmapDifficulty_TextAsset0(difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapAsset: __il::Gc<crate::UnityEngine::TextAsset>) = ".ctor";
            inst fn _ctor_TextAsset1(difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapAsset: __il::Gc<crate::UnityEngine::TextAsset>, lightshowAsset: __il::Gc<crate::UnityEngine::TextAsset>) = ".ctor";
            inst fn get_beatmapAsset() -> __il::Gc<crate::UnityEngine::TextAsset>;
            inst fn get_difficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn get_hasLightshowAsset() -> bool;
            inst fn get_lightshowAsset() -> __il::Gc<crate::UnityEngine::TextAsset>;
            inst fn set_beatmapAsset(value: __il::Gc<crate::UnityEngine::TextAsset>);
            inst fn set_lightshowAsset(value: __il::Gc<crate::UnityEngine::TextAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelDataSO+DifficultyBeatmapSet")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelDataSO/DifficultyBeatmapSet", feature = "BeatmapLevelDataSO+DifficultyBeatmapSet")]
    class BeatmapLevelDataSO_DifficultyBeatmapSet: __il::Il2CppObject {
        fields {
            pub _beatmapCharacteristicSerializedName: __il::Gc<__il::Il2CppString>,
            pub _difficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmap>>>,
        }
        methods {
            inst fn Add(difficultyBeatmap: __il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmap>);
            ctor fn New_IEnumerable_1_0(beatmapCharacteristicSerializedName: __il::Gc<__il::Il2CppString>, difficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmap>>>);
            ctor fn New_Il2CppString1(beatmapCharacteristicSerializedName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_IEnumerable_1_0(beatmapCharacteristicSerializedName: __il::Gc<__il::Il2CppString>, difficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmap>>>) = ".ctor";
            inst fn _ctor_Il2CppString1(beatmapCharacteristicSerializedName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_beatmapCharacteristicSerializedName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficultyBeatmaps() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO_DifficultyBeatmap>>>;
        }
    }
}
