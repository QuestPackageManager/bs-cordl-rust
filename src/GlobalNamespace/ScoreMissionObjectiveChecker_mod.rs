use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreMissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "ScoreMissionObjectiveChecker", feature = "ScoreMissionObjectiveChecker")]
    class ScoreMissionObjectiveChecker: crate::GlobalNamespace::SimpleValueMissionObjectiveChecker, marker = UnityObject {
        fields {
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
        }
        methods {
            inst fn HandleScoreDidChange(multipliedScore: i32, modifiedScore: i32);
            virtual(4) fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
