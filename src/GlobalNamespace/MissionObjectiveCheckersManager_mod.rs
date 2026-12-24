use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectiveCheckersManager")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveCheckersManager", feature = "MissionObjectiveCheckersManager")]
    class MissionObjectiveCheckersManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionObjectiveCheckers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>,
            pub _initData: __il::Gc<crate::GlobalNamespace::MissionObjectiveCheckersManager_InitData>,
            pub _gameplayManager: __il::Gc<crate::GlobalNamespace::ILevelEndActions>,
            pub objectiveDidFailEvent: __il::Gc<crate::System::Action>,
            pub objectiveWasClearedEvent: __il::Gc<crate::System::Action>,
            pub objectivesListDidChangeEvent: __il::Gc<crate::System::Action>,
            pub _activeMissionObjectiveCheckers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>,
        }
        types {
            #[cfg(feature = "MissionObjectiveCheckersManager+InitData")]
            pub InitData = crate::GlobalNamespace::MissionObjectiveCheckersManager_InitData;
        }
        methods {
            inst fn GetMissionObjectiveChecker(missionObjectiveType: __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>) -> __il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>;
            inst fn GetResults() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjectiveResult>>>;
            inst fn HandleLevelFailed();
            inst fn HandleLevelFinished();
            inst fn HandleMissionObjectiveCheckerStatusDidChange(missionObjectiveChecker: __il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn StopChecking();
            inst fn _ctor() = ".ctor";
            inst fn add_objectiveDidFailEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_objectiveWasClearedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_objectivesListDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_activeMissionObjectiveCheckers() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>>>;
            inst fn remove_objectiveDidFailEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_objectiveWasClearedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_objectivesListDidChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_MissionObjectiveCheckersManager+InitData")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveCheckersManager/InitData", feature = "MissionObjectiveCheckersManager+InitData")]
    class MissionObjectiveCheckersManager_InitData: __il::Il2CppObject {
        fields {
            pub missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>,
        }
        methods {
            ctor fn New(missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>);
            inst fn _ctor(missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>) = ".ctor";
        }
    }
}
