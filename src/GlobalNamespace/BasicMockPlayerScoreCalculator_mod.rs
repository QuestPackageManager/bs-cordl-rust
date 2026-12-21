use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BasicMockPlayerScoreCalculator")]
cordl_type! {
    #[il2cpp("", "BasicMockPlayerScoreCalculator", feature = "BasicMockPlayerScoreCalculator")]
    class BasicMockPlayerScoreCalculator: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMockPlayerScoreCalculator,
        }
        fields {
            pub _hitFrequency: f32,
            pub _minScore: i32,
            pub _maxScore: i32,
            pub _random: __il::Gc<crate::System::Random>,
        }
        methods {
            inst fn GetScoreForNote(noteData: __il::Gc<crate::GlobalNamespace::MockNoteData>) -> i32;
            ctor fn New(hitFrequency: f32, minScore: i32, maxScore: i32);
            inst fn _ctor(hitFrequency: f32, minScore: i32, maxScore: i32) = ".ctor";
        }
    }
}
