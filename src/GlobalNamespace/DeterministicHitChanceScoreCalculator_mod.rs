use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DeterministicHitChanceScoreCalculator")]
cordl_type! {
    #[il2cpp("", "DeterministicHitChanceScoreCalculator", feature = "DeterministicHitChanceScoreCalculator")]
    class DeterministicHitChanceScoreCalculator: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMockPlayerScoreCalculator,
        }
        fields {
            pub _hitChance: f32,
            pub _chanceAggregated: f32,
        }
        consts {
            kScorePerHit: i32 = 105i32;
        }
        methods {
            inst fn GetScoreForNote(noteData: __il::Gc<crate::GlobalNamespace::MockNoteData>) -> i32;
            ctor fn New(hitChance: f32);
            inst fn _ctor(hitChance: f32) = ".ctor";
        }
    }
}
