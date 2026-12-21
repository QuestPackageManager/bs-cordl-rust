use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDifficultyMethods")]
cordl_type! {
    #[il2cpp("", "BeatmapDifficultyMethods", feature = "BeatmapDifficultyMethods")]
    class BeatmapDifficultyMethods: __il::Il2CppObject {
        consts {
            kDefaultDifficultyNjs: f32 = 10f32;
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
