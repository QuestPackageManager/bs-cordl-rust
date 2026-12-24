use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RelativeScoreAndImmediateRankCounter")]
cordl_type! {
    #[il2cpp("", "RelativeScoreAndImmediateRankCounter", feature = "RelativeScoreAndImmediateRankCounter")]
    class RelativeScoreAndImmediateRankCounter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
            pub relativeScoreOrImmediateRankDidChangeEvent: __il::Gc<crate::System::Action>,
            pub _relativeScore_k__BackingField: f32,
            pub _immediateRank_k__BackingField: crate::GlobalNamespace::RankModel_Rank,
        }
        methods {
            inst fn HandleScoreDidChange(scoreWithoutModifiers: i32, scoreWithModifiers: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn UpdateRelativeScoreAndImmediateRank(score: i32, modifiedScore: i32, maxPossibleScore: i32, maxPossibleModifiedScore: i32);
            inst fn _ctor() = ".ctor";
            inst fn add_relativeScoreOrImmediateRankDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_immediateRank() -> crate::GlobalNamespace::RankModel_Rank;
            inst fn get_relativeScore() -> f32;
            inst fn remove_relativeScoreOrImmediateRankDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_immediateRank(value: crate::GlobalNamespace::RankModel_Rank);
            inst fn set_relativeScore(value: f32);
        }
    }
}
