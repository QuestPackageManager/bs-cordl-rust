use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutScoreSpawner")]
cordl_type! {
    #[il2cpp("", "NoteCutScoreSpawner", feature = "NoteCutScoreSpawner")]
    class NoteCutScoreSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _flyingScoreSpawner: __il::Gc<crate::GlobalNamespace::FlyingScoreSpawner>,
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
        }
        methods {
            inst fn HandleScoringForNoteStarted(scoringElement: __il::Gc<crate::GlobalNamespace::ScoringElement>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
