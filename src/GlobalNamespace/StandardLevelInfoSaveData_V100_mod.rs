use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelInfoSaveData_V100")]
cordl_type! {
    #[il2cpp("", "StandardLevelInfoSaveData_V100", feature = "StandardLevelInfoSaveData_V100")]
    class StandardLevelInfoSaveData_V100: __il::Il2CppObject {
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
            pub _difficultyBeatmaps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_V100_DifficultyBeatmap>>>,
        }
        consts {
            kCurrentVersion: &'static str = "1.0.0";
        }
        types {
            #[cfg(feature = "StandardLevelInfoSaveData_V100+DifficultyBeatmap")]
            pub DifficultyBeatmap = crate::GlobalNamespace::StandardLevelInfoSaveData_V100_DifficultyBeatmap;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beatsPerMinute() -> f32;
            inst fn get_coverImageFilename() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficultyBeatmaps() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::StandardLevelInfoSaveData_V100_DifficultyBeatmap>>>;
            inst fn get_environmentName() -> __il::Gc<__il::Il2CppString>;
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
#[cfg(feature = "cordl_class_StandardLevelInfoSaveData_V100+DifficultyBeatmap")]
cordl_type! {
    #[il2cpp("", "StandardLevelInfoSaveData_V100/DifficultyBeatmap", feature = "StandardLevelInfoSaveData_V100+DifficultyBeatmap")]
    class StandardLevelInfoSaveData_V100_DifficultyBeatmap: __il::Il2CppObject {
        fields {
            pub _difficulty: __il::Gc<__il::Il2CppString>,
            pub _difficultyRank: i32,
            pub _beatmapFilename: __il::Gc<__il::Il2CppString>,
            pub _noteJumpMovementSpeed: f32,
            pub _noteJumpStartBeatOffset: i32,
        }
        methods {
            ctor fn New(difficultyName: __il::Gc<__il::Il2CppString>, difficultyRank: i32, beatmapFilename: __il::Gc<__il::Il2CppString>, noteJumpMovementSpeed: f32, noteJumpStartBeatOffset: i32);
            inst fn _ctor(difficultyName: __il::Gc<__il::Il2CppString>, difficultyRank: i32, beatmapFilename: __il::Gc<__il::Il2CppString>, noteJumpMovementSpeed: f32, noteJumpStartBeatOffset: i32) = ".ctor";
            inst fn get_beatmapFilename() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficulty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_difficultyRank() -> i32;
            inst fn get_noteJumpMovementSpeed() -> f32;
            inst fn get_noteJumpStartBeatOffset() -> i32;
        }
    }
}
