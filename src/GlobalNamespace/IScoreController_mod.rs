use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IScoreController")]
cordl_type! {
    #[il2cpp("", "IScoreController", feature = "IScoreController")]
    interface IScoreController, contract = IScoreController_Methods {
        methods {
            virtual(13) fn SetEnabled(enabled: bool);
            virtual(2) fn add_multiplierDidChangeEvent(value: __il::Gc<crate::System::Action_2<i32, f32>>);
            virtual(0) fn add_scoreDidChangeEvent(value: __il::Gc<crate::System::Action_2<i32, i32>>);
            virtual(6) fn add_scoringForNoteFinishedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>);
            virtual(4) fn add_scoringForNoteStartedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>);
            virtual(12) fn get_immediateMaxPossibleModifiedScore() -> i32;
            virtual(10) fn get_immediateMaxPossibleMultipliedScore() -> i32;
            virtual(8) fn get_invalidated() -> bool;
            virtual(11) fn get_modifiedScore() -> i32;
            virtual(9) fn get_multipliedScore() -> i32;
            virtual(3) fn remove_multiplierDidChangeEvent(value: __il::Gc<crate::System::Action_2<i32, f32>>);
            virtual(1) fn remove_scoreDidChangeEvent(value: __il::Gc<crate::System::Action_2<i32, i32>>);
            virtual(7) fn remove_scoringForNoteFinishedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>);
            virtual(5) fn remove_scoringForNoteStartedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>);
        }
    }
}
