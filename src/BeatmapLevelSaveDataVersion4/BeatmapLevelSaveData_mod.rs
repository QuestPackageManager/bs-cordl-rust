use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "BeatmapLevelSaveData", feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData")]
    class BeatmapLevelSaveData: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<__il::Il2CppString>,
            pub song: crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_SongData,
            pub audio: crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_AudioData,
            pub songPreviewFilename: __il::Gc<__il::Il2CppString>,
            pub coverImageFilename: __il::Gc<__il::Il2CppString>,
            pub environmentNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub colorSchemes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_ColorScheme>>>,
            pub difficultyBeatmaps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_DifficultyBeatmap>>>,
        }
        consts {
            kCurrentVersion: &'static str = "4.0.1";
        }
        types {
            #[cfg(feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+AudioData")]
            pub AudioData = crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_AudioData;
            #[cfg(feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+BeatmapAuthors")]
            pub BeatmapAuthors = crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_BeatmapAuthors;
            #[cfg(feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+ColorScheme")]
            pub ColorScheme = crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_ColorScheme;
            #[cfg(feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+DifficultyBeatmap")]
            pub DifficultyBeatmap = crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_DifficultyBeatmap;
            #[cfg(feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+SongData")]
            pub SongData = crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_SongData;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+AudioData")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "BeatmapLevelSaveData/AudioData", feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+AudioData")]
    struct BeatmapLevelSaveData_AudioData {
        fields {
            pub songFilename: __il::Gc<__il::Il2CppString>,
            pub songDuration: f32,
            pub audioDataFilename: __il::Gc<__il::Il2CppString>,
            pub bpm: f32,
            pub lufs: f32,
            pub previewStartTime: f32,
            pub previewDuration: f32,
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+BeatmapAuthors")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "BeatmapLevelSaveData/BeatmapAuthors", feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+BeatmapAuthors")]
    struct BeatmapLevelSaveData_BeatmapAuthors {
        fields {
            pub mappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub lighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+ColorScheme")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "BeatmapLevelSaveData/ColorScheme", feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+ColorScheme")]
    class BeatmapLevelSaveData_ColorScheme: __il::Il2CppObject {
        fields {
            pub colorSchemeName: __il::Gc<__il::Il2CppString>,
            pub overrideNotes: bool,
            pub saberAColor: __il::Gc<__il::Il2CppString>,
            pub saberBColor: __il::Gc<__il::Il2CppString>,
            pub obstaclesColor: __il::Gc<__il::Il2CppString>,
            pub overrideLights: bool,
            pub environmentColor0: __il::Gc<__il::Il2CppString>,
            pub environmentColor1: __il::Gc<__il::Il2CppString>,
            pub environmentColor0Boost: __il::Gc<__il::Il2CppString>,
            pub environmentColor1Boost: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+DifficultyBeatmap")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "BeatmapLevelSaveData/DifficultyBeatmap", feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+DifficultyBeatmap")]
    class BeatmapLevelSaveData_DifficultyBeatmap: __il::Il2CppObject {
        fields {
            pub characteristic: __il::Gc<__il::Il2CppString>,
            pub difficulty: __il::Gc<__il::Il2CppString>,
            pub beatmapAuthors: crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData_BeatmapAuthors,
            pub environmentNameIdx: i32,
            pub beatmapColorSchemeIdx: i32,
            pub noteJumpMovementSpeed: f32,
            pub noteJumpStartBeatOffset: f32,
            pub lightshowDataFilename: __il::Gc<__il::Il2CppString>,
            pub beatmapDataFilename: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+SongData")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "BeatmapLevelSaveData/SongData", feature = "BeatmapLevelSaveDataVersion4+BeatmapLevelSaveData+SongData")]
    struct BeatmapLevelSaveData_SongData {
        fields {
            pub title: __il::Gc<__il::Il2CppString>,
            pub subTitle: __il::Gc<__il::Il2CppString>,
            pub author: __il::Gc<__il::Il2CppString>,
        }
    }
}
