use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissScoringElement")]
cordl_type! {
    #[il2cpp("", "MissScoringElement", feature = "MissScoringElement")]
    class MissScoringElement: crate::GlobalNamespace::ScoringElement, fields_at = 0x24 {
        fields {
            pub _multiplierEventType: crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType,
            pub _wouldBeCorrectCutBestPossibleMultiplierEventType: crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType,
        }
        types {
            #[cfg(feature = "MissScoringElement+Pool")]
            pub Pool = crate::GlobalNamespace::MissScoringElement_Pool;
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
#[cfg(feature = "cordl_class_MissScoringElement+Pool")]
cordl_type! {
    #[il2cpp("", "MissScoringElement/Pool", feature = "MissScoringElement+Pool")]
    class MissScoringElement_Pool: crate::GlobalNamespace::ScoringElement_Pool_1<__il::Gc<crate::GlobalNamespace::MissScoringElement>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
