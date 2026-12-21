use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDifficultySerializedMethods")]
cordl_type! {
    #[il2cpp("", "BeatmapDifficultySerializedMethods", feature = "BeatmapDifficultySerializedMethods")]
    class BeatmapDifficultySerializedMethods: __il::Il2CppObject {
        consts {
            kDifficultyEasySerializedName: &'static str = "Easy";
            kDifficultyExpertPlusNameSerializedLegacy: &'static str = "Expert+";
            kDifficultyExpertPlusSerializedName: &'static str = "ExpertPlus";
            kDifficultyExpertSerializedName: &'static str = "Expert";
            kDifficultyHardSerializedName: &'static str = "Hard";
            kDifficultyNormalSerializedName: &'static str = "Normal";
            kDifficultyUnknownSerializedName: &'static str = "Unknown";
        }
        methods {
            static fn BeatmapDifficultyFromSerializedName(name: __il::Gc<__il::Il2CppString>, difficulty: __il::ByRefMut<crate::GlobalNamespace::BeatmapDifficulty>) -> bool;
            static fn SerializedName(difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
