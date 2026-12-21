use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDifficultyMethods")]
cordl_type! {
    #[il2cpp("", "BeatmapDifficultyMethods", feature = "BeatmapDifficultyMethods")]
    class BeatmapDifficultyMethods: __il::Il2CppObject {
        consts {
            kDefaultDifficultyNjs: f32 = 10f32;
            kDifficultyEasyLocalizationKey: &'static str = "DIFFICULTY_EASY";
            kDifficultyEasyShortLocalizationKey: &'static str = "DIFFICULTY_EASY_SHORT";
            kDifficultyExpertLocalizationKey: &'static str = "DIFFICULTY_EXPERT";
            kDifficultyExpertPlusLocalizationKey: &'static str = "DIFFICULTY_EXPERT_PLUS";
            kDifficultyExpertPlusShortLocalizationKey: &'static str = "DIFFICULTY_EXPERT_PLUS_SHORT";
            kDifficultyExpertShortLocalizationKey: &'static str = "DIFFICULTY_EXPERT_SHORT";
            kDifficultyHardLocalizationKey: &'static str = "DIFFICULTY_HARD";
            kDifficultyHardShortLocalizationKey: &'static str = "DIFFICULTY_HARD_SHORT";
            kDifficultyNormalLocalizationKey: &'static str = "DIFFICULTY_NORMAL";
            kDifficultyNormalShortLocalizationKey: &'static str = "DIFFICULTY_NORMAL_SHORT";
            kDifficultyUnknownLocalizationKey: &'static str = "DIFFICULTY_UNKNOWN";
            kDifficultyUnknownShortLocalizationKey: &'static str = "DIFFICULTY_UNKNOWN_SHORT";
            kExpertDifficultyNjs: f32 = 12f32;
            kExpertPlusDifficultyNjs: f32 = 16f32;
            kFastNotesNjs: f32 = 20f32;
        }
        methods {
            static fn DefaultNoteJumpMovementSpeed(difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> f32;
            static fn DefaultRating(difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> i32;
            static fn Name(difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> __il::Gc<__il::Il2CppString>;
            static fn NoteJumpMovementSpeed(difficulty: crate::GlobalNamespace::BeatmapDifficulty, noteJumpMovementSpeed: f32, fastNotes: bool) -> f32;
            static fn ShortName(difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
