use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelSO")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelSO", feature = "BeatmapLevelSO")]
    class BeatmapLevelSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IAssetSongPreviewAudioClipProvider,
        }
        fields {
            pub _version: i32,
            pub _levelID: __il::Gc<__il::Il2CppString>,
            pub _songName: __il::Gc<__il::Il2CppString>,
            pub _songSubName: __il::Gc<__il::Il2CppString>,
            pub _songAuthorName: __il::Gc<__il::Il2CppString>,
            pub _levelAuthorName: __il::Gc<__il::Il2CppString>,
            pub _previewAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _beatsPerMinute: f32,
            pub _integratedLufs: f32,
            pub _songTimeOffset: f32,
            pub _shuffle: f32,
            pub _shufflePeriod: f32,
            pub _previewStartTime: f32,
            pub _previewDuration: f32,
            pub _songDuration: f32,
            pub _coverImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub _environmentName: crate::GlobalNamespace::EnvironmentName,
            pub _allDirectionsEnvironmentName: crate::GlobalNamespace::EnvironmentName,
            pub _environmentNames: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::EnvironmentName>>,
            pub _colorSchemes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_ColorScheme>>>,
            pub _previewDifficultyBeatmapSets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmapSet>>>,
            pub _contentRating: crate::GlobalNamespace::PlayerSensitivityFlag,
        }
        types {
            #[cfg(feature = "BeatmapLevelSO+ColorScheme")]
            pub ColorScheme = crate::GlobalNamespace::BeatmapLevelSO_ColorScheme;
            #[cfg(feature = "BeatmapLevelSO+PreviewDifficultyBeatmap")]
            pub PreviewDifficultyBeatmap = crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmap;
            #[cfg(feature = "BeatmapLevelSO+PreviewDifficultyBeatmapSet")]
            pub PreviewDifficultyBeatmapSet = crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmapSet;
        }
        methods {
            inst fn IncrementVersion();
            ctor fn New();
            inst fn SetCoverImage(coverImage: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn SetData(levelID: __il::Gc<__il::Il2CppString>, songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, songAuthorName: __il::Gc<__il::Il2CppString>, levelAuthorName: __il::Gc<__il::Il2CppString>, beatsPerMinute: f32, songTimeOffset: f32, songDuration: f32, shuffle: f32, shufflePeriod: f32, previewStartTime: f32, previewDuration: f32, coverImage: __il::Gc<crate::UnityEngine::Sprite>, environmentName: crate::GlobalNamespace::EnvironmentName, allDirectionEnvironmentName: crate::GlobalNamespace::EnvironmentName, environmentNames: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::EnvironmentName>>, colorSchemes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_ColorScheme>>>);
            inst fn SetIntegratedLufs(integratedLufs: f32);
            inst fn SetPreviewAudioClip(audioClip: __il::Gc<crate::UnityEngine::AudioClip>);
            inst fn SetPreviewDifficultyBeatmaps(previewDifficultyBeatmapSets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmapSet>>>);
            inst fn SetSongDuration(songDuration: f32);
            inst fn __SetEnvironmentName(targetEnvironmentName: crate::GlobalNamespace::EnvironmentName);
            inst fn _ctor() = ".ctor";
            inst fn get_allDirectionsEnvironmentName() -> crate::GlobalNamespace::EnvironmentName;
            inst fn get_beatsPerMinute() -> f32;
            inst fn get_colorSchemes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_ColorScheme>>>;
            inst fn get_contentRating() -> crate::GlobalNamespace::PlayerSensitivityFlag;
            inst fn get_coverImage() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_environmentName() -> crate::GlobalNamespace::EnvironmentName;
            inst fn get_environmentNames() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::EnvironmentName>>;
            inst fn get_hasPrecalculatedData() -> bool;
            inst fn get_integratedLufs() -> f32;
            inst fn get_levelAuthorName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_levelID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_previewDifficultyBeatmapSets() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmapSet>>>;
            inst fn get_previewDuration() -> f32;
            inst fn get_previewStartTime() -> f32;
            inst fn get_shuffle() -> f32;
            inst fn get_shufflePeriod() -> f32;
            inst fn get_songAuthorName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songDuration() -> f32;
            inst fn get_songName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songPreviewAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            inst fn get_songSubName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songTimeOffset() -> f32;
            inst fn get_version() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelSO+ColorScheme")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelSO/ColorScheme", feature = "BeatmapLevelSO+ColorScheme")]
    class BeatmapLevelSO_ColorScheme: __il::Il2CppObject {
        fields {
            pub _colorSchemeId: __il::Gc<__il::Il2CppString>,
            pub _overrideNotes: bool,
            pub _saberAColor: crate::UnityEngine::Color,
            pub _saberBColor: crate::UnityEngine::Color,
            pub _obstaclesColor: crate::UnityEngine::Color,
            pub _overrideLights: bool,
            pub _environmentColor0: crate::UnityEngine::Color,
            pub _environmentColor1: crate::UnityEngine::Color,
            pub _environmentColor0Boost: crate::UnityEngine::Color,
            pub _environmentColor1Boost: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New(colorSchemeId: __il::Gc<__il::Il2CppString>, overrideNotes: bool, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color, overrideLights: bool, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color);
            inst fn _ctor(colorSchemeId: __il::Gc<__il::Il2CppString>, overrideNotes: bool, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color, overrideLights: bool, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color) = ".ctor";
            inst fn get_colorSchemeId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_environmentColor0() -> crate::UnityEngine::Color;
            inst fn get_environmentColor0Boost() -> crate::UnityEngine::Color;
            inst fn get_environmentColor1() -> crate::UnityEngine::Color;
            inst fn get_environmentColor1Boost() -> crate::UnityEngine::Color;
            inst fn get_obstaclesColor() -> crate::UnityEngine::Color;
            inst fn get_overrideLights() -> bool;
            inst fn get_overrideNotes() -> bool;
            inst fn get_saberAColor() -> crate::UnityEngine::Color;
            inst fn get_saberBColor() -> crate::UnityEngine::Color;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelSO+PreviewDifficultyBeatmap")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelSO/PreviewDifficultyBeatmap", feature = "BeatmapLevelSO+PreviewDifficultyBeatmap")]
    class BeatmapLevelSO_PreviewDifficultyBeatmap: __il::Il2CppObject {
        fields {
            pub _difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _environmentNameIdx: i32,
            pub _beatmapColorSchemeIdx: i32,
            pub _noteJumpMovementSpeed: f32,
            pub _noteJumpStartBeatOffset: f32,
            pub _notesCount: i32,
            pub _obstaclesCount: i32,
            pub _bombsCount: i32,
            pub _cuttableBeatmapObjectsCount: i32,
        }
        methods {
            ctor fn New(difficulty: crate::GlobalNamespace::BeatmapDifficulty, noteJumpMovementSpeed: f32, noteJumpStartBeatOffset: f32, environmentNameIdx: i32, beatmapColorSchemeIdx: i32, notesCount: i32, cuttableBeatmapObjectsCount: i32, obstaclesCount: i32, bombsCount: i32);
            inst fn _ctor(difficulty: crate::GlobalNamespace::BeatmapDifficulty, noteJumpMovementSpeed: f32, noteJumpStartBeatOffset: f32, environmentNameIdx: i32, beatmapColorSchemeIdx: i32, notesCount: i32, cuttableBeatmapObjectsCount: i32, obstaclesCount: i32, bombsCount: i32) = ".ctor";
            inst fn get_beatmapColorSchemeIdx() -> i32;
            inst fn get_bombsCount() -> i32;
            inst fn get_cuttableBeatmapObjectsCount() -> i32;
            inst fn get_difficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn get_environmentNameIdx() -> i32;
            inst fn get_noteJumpMovementSpeed() -> f32;
            inst fn get_noteJumpStartBeatOffset() -> f32;
            inst fn get_notesCount() -> i32;
            inst fn get_obstaclesCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelSO+PreviewDifficultyBeatmapSet")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelSO/PreviewDifficultyBeatmapSet", feature = "BeatmapLevelSO+PreviewDifficultyBeatmapSet")]
    class BeatmapLevelSO_PreviewDifficultyBeatmapSet: __il::Il2CppObject {
        fields {
            pub _beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub _previewDifficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmap>>>,
        }
        methods {
            inst fn Add(previewDifficultyBeatmap: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmap>);
            ctor fn New_BeatmapCharacteristicSO0(beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>);
            ctor fn New_List_1_1(beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, previewDifficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmap>>>);
            inst fn _ctor_BeatmapCharacteristicSO0(beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>) = ".ctor";
            inst fn _ctor_List_1_1(beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, previewDifficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmap>>>) = ".ctor";
            inst fn get_beatmapCharacteristic() -> crate::GlobalNamespace::BeatmapCharacteristic;
            inst fn get_difficultyBeatmaps() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_PreviewDifficultyBeatmap>>>;
        }
    }
}
