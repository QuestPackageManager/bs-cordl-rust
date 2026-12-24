use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveChecker", feature = "MissionObjectiveChecker")]
    class MissionObjectiveChecker: crate::UnityEngine::MonoBehaviour, contract = MissionObjectiveChecker_Methods, marker = UnityObject {
        fields {
            pub _missionObjectiveType: __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>,
            pub statusDidChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>,
            pub checkedValueDidChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>,
            pub _status: crate::GlobalNamespace::MissionObjectiveChecker_Status,
            pub _checkedValue: i32,
            pub _missionObjective: __il::Gc<crate::GlobalNamespace::MissionObjective>,
            pub _disableChecking: bool,
        }
        types {
            #[cfg(feature = "MissionObjectiveChecker+Status")]
            pub Status = crate::GlobalNamespace::MissionObjectiveChecker_Status;
        }
        methods {
            abstract(4) fn Init();
            ctor fn New();
            inst fn SetCheckedMissionObjective(missionObjective: __il::Gc<crate::GlobalNamespace::MissionObjective>);
            inst fn _ctor() = ".ctor";
            inst fn add_checkedValueDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>);
            inst fn add_statusDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>);
            inst fn get_checkedValue() -> i32;
            inst fn get_disableChecking() -> bool;
            inst fn get_missionObjective() -> __il::Gc<crate::GlobalNamespace::MissionObjective>;
            inst fn get_missionObjectiveType() -> __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>;
            inst fn get_status() -> crate::GlobalNamespace::MissionObjectiveChecker_Status;
            inst fn remove_checkedValueDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>);
            inst fn remove_statusDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>);
            inst fn set_checkedValue(value: i32);
            inst fn set_disableChecking(value: bool);
            inst fn set_status(value: crate::GlobalNamespace::MissionObjectiveChecker_Status);
        }
    }
}
#[cfg(feature = "cordl_class_MissionObjectiveChecker+Status")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveChecker/Status")]
    enum MissionObjectiveChecker_Status: i32 {
        Cleared = 3i32,
        Failed = 4i32,
        None = 0i32,
        NotClearedYet = 1i32,
        NotFailedYet = 2i32,
    }
}
