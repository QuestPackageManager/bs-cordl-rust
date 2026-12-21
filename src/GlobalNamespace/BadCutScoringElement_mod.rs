use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BadCutScoringElement")]
cordl_type! {
    #[il2cpp("", "BadCutScoringElement", feature = "BadCutScoringElement")]
    class BadCutScoringElement: crate::GlobalNamespace::ScoringElement, fields_at = 0x24 {
        fields {
            pub _multiplierEventType: crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType,
            pub _wouldBeCorrectCutBestPossibleMultiplierEventType: crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType,
        }
        types {
            #[cfg(feature = "BadCutScoringElement+Pool")]
            pub Pool = crate::GlobalNamespace::BadCutScoringElement_Pool;
        }
        methods {
            inst fn Init(noteData: __il::Gc<crate::GlobalNamespace::NoteData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_cutScore() -> i32;
            virtual(8) fn get_executionOrder() -> i32;
            virtual(7) fn get_multiplierEventType() -> crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType;
            virtual(6) fn get_wouldBeCorrectCutBestPossibleMultiplierEventType() -> crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType;
        }
    }
}
#[cfg(feature = "cordl_class_BadCutScoringElement+Pool")]
cordl_type! {
    #[il2cpp("", "BadCutScoringElement/Pool", feature = "BadCutScoringElement+Pool")]
    class BadCutScoringElement_Pool: crate::GlobalNamespace::ScoringElement_Pool_1<__il::Gc<crate::GlobalNamespace::BadCutScoringElement>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
