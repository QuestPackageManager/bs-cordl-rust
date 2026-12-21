use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDifficultyMaskExtensions")]
cordl_type! {
    #[il2cpp("", "BeatmapDifficultyMaskExtensions", feature = "BeatmapDifficultyMaskExtensions")]
    class BeatmapDifficultyMaskExtensions: __il::Il2CppObject {
        methods {
            static fn Contains_BeatmapDifficulty0(mask: crate::GlobalNamespace::BeatmapDifficultyMask, difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> bool = "Contains";
            static fn Contains_BeatmapDifficultyMask1(mask: crate::GlobalNamespace::BeatmapDifficultyMask, other: crate::GlobalNamespace::BeatmapDifficultyMask) -> bool = "Contains";
            static fn DifferenceFrom(mask: crate::GlobalNamespace::BeatmapDifficultyMask, other: crate::GlobalNamespace::BeatmapDifficultyMask) -> i32;
            static fn FromMask(mask: crate::GlobalNamespace::BeatmapDifficultyMask) -> crate::GlobalNamespace::BeatmapDifficulty;
            static fn FromMaskMaybe(mask: crate::GlobalNamespace::BeatmapDifficultyMask) -> crate::System::Nullable_1<crate::GlobalNamespace::BeatmapDifficulty>;
            static fn LocalizedKey(mask: crate::GlobalNamespace::BeatmapDifficultyMask) -> __il::Gc<__il::Il2CppString>;
            static fn ShortLocalizedKey(mask: crate::GlobalNamespace::BeatmapDifficultyMask) -> __il::Gc<__il::Il2CppString>;
            static fn ToHexString(mask: crate::GlobalNamespace::BeatmapDifficultyMask) -> __il::Gc<__il::Il2CppString>;
            static fn ToMask(difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> crate::GlobalNamespace::BeatmapDifficultyMask;
        }
    }
}
