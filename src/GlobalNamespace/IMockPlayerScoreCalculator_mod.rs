use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMockPlayerScoreCalculator")]
cordl_type! {
    #[il2cpp("", "IMockPlayerScoreCalculator", feature = "IMockPlayerScoreCalculator")]
    interface IMockPlayerScoreCalculator, contract = IMockPlayerScoreCalculator_Methods {
        methods {
            virtual(0) fn GetScoreForNote(noteData: __il::Gc<crate::GlobalNamespace::MockNoteData>) -> i32;
        }
    }
}
