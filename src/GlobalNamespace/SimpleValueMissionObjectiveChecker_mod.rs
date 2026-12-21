use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleValueMissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "SimpleValueMissionObjectiveChecker", feature = "SimpleValueMissionObjectiveChecker")]
    class SimpleValueMissionObjectiveChecker: crate::GlobalNamespace::MissionObjectiveChecker {
        methods {
            inst fn CheckAndUpdateStatus();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
