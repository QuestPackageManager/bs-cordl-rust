use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FullComboMissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "FullComboMissionObjectiveChecker", feature = "FullComboMissionObjectiveChecker")]
    class FullComboMissionObjectiveChecker: crate::GlobalNamespace::MissionObjectiveChecker, marker = UnityObject {
        fields {
            pub _comboController: __il::Gc<crate::GlobalNamespace::ComboController>,
        }
        methods {
            inst fn HandleComboBreakingEventHappened();
            virtual(4) fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
