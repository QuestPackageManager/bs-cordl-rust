use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelInfoSaveData")]
cordl_type! {
    #[il2cpp("", "StandardLevelInfoSaveData", feature = "StandardLevelInfoSaveData")]
    class StandardLevelInfoSaveData: __il::Il2CppObject {
        fields {
            pub _version: __il::Gc<__il::Il2CppString>,
            pub _songName: __il::Gc<__il::Il2CppString>,
            pub _songSubName: __il::Gc<__il::Il2CppString>,
            pub _songAuthorName: __il::Gc<__il::Il2CppString>,
            pub _levelAuthorName: __il::Gc<__il::Il2CppString>,
            pub _beatsPerMinute: f32,
            pub _songTimeOffset: f32,
            pub _shuffle: f32,
            pub _shufflePeriod: f32,
            pub _previewStartTime: f32,
            pub _previewDuration: f32,
            pub _songFilename: __il::Gc<__il::Il2CppString>,
            pub _coverImageFilename: __il::Gc<__il::Il2CppString>,
            pub _environmentName: __il::Gc<__il::Il2CppString>,
            pub _allDirectionsEnvironmentName: __il::Gc<__il::Il2CppString>,
            pub _environmentNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _colorSchemes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelColorSchemeSaveData>>>,
            pub _difficultyBeatmapSets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmapSet>>>,
        }
        consts {
            kCurrentVersion: &'static str = "2.1.0";
            kDefaultBeatmapCharacteristicName: &'static str = "Standard";
        }
        types {
            #[cfg(feature = "StandardLevelInfoSaveData+DifficultyBeatmap")]
            pub DifficultyBeatmap = crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmap;
            #[cfg(feature = "StandardLevelInfoSaveData+DifficultyBeatmapSet")]
            pub DifficultyBeatmapSet = crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmapSet;
        }
        methods {
            static fn DeserializeFromJSONString(stringData: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData>;
            ctor fn New(songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, songAuthorName: __il::Gc<__il::Il2CppString>, levelAuthorName: __il::Gc<__il::Il2CppString>, beatsPerMinute: f32, songTimeOffset: f32, shuffle: f32, shufflePeriod: f32, previewStartTime: f32, previewDuration: f32, songFilename: __il::Gc<__il::Il2CppString>, coverImageFilename: __il::Gc<__il::Il2CppString>, environmentName: __il::Gc<__il::Il2CppString>, allDirectionsEnvironmentName: __il::Gc<__il::Il2CppString>, environmentNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, colorSchemes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelColorSchemeSaveData>>>, difficultyBeatmapSets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmapSet>>>);
            inst fn _ctor(songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, songAuthorName: __il::Gc<__il::Il2CppString>, levelAuthorName: __il::Gc<__il::Il2CppString>, beatsPerMinute: f32, songTimeOffset: f32, shuffle: f32, shufflePeriod: f32, previewStartTime: f32, previewDuration: f32, songFilename: __il::Gc<__il::Il2CppString>, coverImageFilename: __il::Gc<__il::Il2CppString>, environmentName: __il::Gc<__il::Il2CppString>, allDirectionsEnvironmentName: __il::Gc<__il::Il2CppString>, environmentNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, colorSchemes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelColorSchemeSaveData>>>, difficultyBeatmapSets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmapSet>>>) = ".ctor";
            inst fn get_allDirectionsEnvironmentName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_beatsPerMinute() -> f32;
            inst fn get_colorSchemes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelColorSchemeSaveData>>>;
            inst fn get_coverImageFilename() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficultyBeatmapSets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmapSet>>>;
            inst fn get_environmentName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_environmentNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_hasAllData() -> bool;
            inst fn get_levelAuthorName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_previewDuration() -> f32;
            inst fn get_previewStartTime() -> f32;
            inst fn get_shuffle() -> f32;
            inst fn get_shufflePeriod() -> f32;
            inst fn get_songAuthorName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songFilename() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songSubName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_songTimeOffset() -> f32;
            inst fn get_version() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_StandardLevelInfoSaveData+DifficultyBeatmap")]
cordl_type! {
    #[il2cpp("", "StandardLevelInfoSaveData/DifficultyBeatmap", feature = "StandardLevelInfoSaveData+DifficultyBeatmap")]
    class StandardLevelInfoSaveData_DifficultyBeatmap: __il::Il2CppObject {
        fields {
            pub _difficulty: __il::Gc<__il::Il2CppString>,
            pub _difficultyRank: i32,
            pub _beatmapFilename: __il::Gc<__il::Il2CppString>,
            pub _noteJumpMovementSpeed: f32,
            pub _noteJumpStartBeatOffset: f32,
            pub _beatmapColorSchemeIdx: i32,
            pub _environmentNameIdx: i32,
        }
        methods {
            ctor fn New(difficultyName: __il::Gc<__il::Il2CppString>, difficultyRank: i32, beatmapFilename: __il::Gc<__il::Il2CppString>, noteJumpMovementSpeed: f32, noteJumpStartBeatOffset: f32, beatmapColorSchemeIdx: i32, environmentNameIdx: i32);
            inst fn _ctor(difficultyName: __il::Gc<__il::Il2CppString>, difficultyRank: i32, beatmapFilename: __il::Gc<__il::Il2CppString>, noteJumpMovementSpeed: f32, noteJumpStartBeatOffset: f32, beatmapColorSchemeIdx: i32, environmentNameIdx: i32) = ".ctor";
            inst fn get_beatmapColorSchemeIdx() -> i32;
            inst fn get_beatmapFilename() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficulty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficultyRank() -> i32;
            inst fn get_environmentNameIdx() -> i32;
            inst fn get_noteJumpMovementSpeed() -> f32;
            inst fn get_noteJumpStartBeatOffset() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_StandardLevelInfoSaveData+DifficultyBeatmapSet")]
cordl_type! {
    #[il2cpp("", "StandardLevelInfoSaveData/DifficultyBeatmapSet", feature = "StandardLevelInfoSaveData+DifficultyBeatmapSet")]
    class StandardLevelInfoSaveData_DifficultyBeatmapSet: __il::Il2CppObject {
        fields {
            pub _beatmapCharacteristicName: __il::Gc<__il::Il2CppString>,
            pub _difficultyBeatmaps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmap>>>,
        }
        methods {
            ctor fn New(beatmapCharacteristicName: __il::Gc<__il::Il2CppString>, difficultyBeatmaps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmap>>>);
            inst fn _ctor(beatmapCharacteristicName: __il::Gc<__il::Il2CppString>, difficultyBeatmaps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmap>>>) = ".ctor";
            inst fn get_beatmapCharacteristicName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficultyBeatmaps() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_DifficultyBeatmap>>>;
        }
    }
}
