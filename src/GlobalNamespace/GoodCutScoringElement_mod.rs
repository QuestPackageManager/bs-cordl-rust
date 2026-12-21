use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GoodCutScoringElement")]
cordl_type! {
    #[il2cpp("", "GoodCutScoringElement", feature = "GoodCutScoringElement")]
    class GoodCutScoringElement: crate::GlobalNamespace::ScoringElement {
        implements {
            crate::GlobalNamespace::ICutScoreBufferDidFinishReceiver,
        }
        fields {
            pub _cutScoreBuffer: __il::Gc<crate::GlobalNamespace::CutScoreBuffer>,
            pub _multiplierEventType: crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType,
            pub _wouldBeCorrectCutBestPossibleMultiplierEventType: crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType,
        }
        types {
            #[cfg(feature = "GoodCutScoringElement+Pool")]
            pub Pool = crate::GlobalNamespace::GoodCutScoringElement_Pool;
        }
        methods {
            inst fn HandleCutScoreBufferDidFinish(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::CutScoreBuffer>);
            inst fn Init(noteCutInfo: crate::GlobalNamespace::NoteCutInfo);
            ctor fn New();
            virtual(9) fn Reinitialize();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_cutScore() -> i32;
            inst fn get_cutScoreBuffer() -> __il::Gc<crate::GlobalNamespace::IReadonlyCutScoreBuffer>;
            virtual(8) fn get_executionOrder() -> i32;
            virtual(7) fn get_multiplierEventType() -> crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType;
            virtual(6) fn get_wouldBeCorrectCutBestPossibleMultiplierEventType() -> crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType;
        }
    }
}
#[cfg(feature = "cordl_class_GoodCutScoringElement+Pool")]
cordl_type! {
    #[il2cpp("", "GoodCutScoringElement/Pool", feature = "GoodCutScoringElement+Pool")]
    class GoodCutScoringElement_Pool: crate::GlobalNamespace::ScoringElement_Pool_1<__il::Gc<crate::GlobalNamespace::GoodCutScoringElement>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
