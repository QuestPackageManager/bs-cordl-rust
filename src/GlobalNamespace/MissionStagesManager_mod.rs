use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionStagesManager")]
cordl_type! {
    #[il2cpp("", "MissionStagesManager", feature = "MissionStagesManager")]
    class MissionStagesManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionStageLockView: __il::Gc<crate::GlobalNamespace::MissionStageLockView>,
            pub _missionStages: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionStage>>>,
            pub _firstLockedMissionStage: __il::Gc<crate::GlobalNamespace::MissionStage>,
        }
        methods {
            inst fn InitStages();
            ctor fn New();
            inst fn UpdateFirtsLockedMissionStage(numberOfClearedMissions: i32);
            inst fn UpdateStageLockPosition();
            inst fn UpdateStageLockPositionAnimated(animated: bool, animationDuration: f32);
            inst fn UpdateStageLockText(numberOfClearedMissions: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_firstLockedMissionStage() -> __il::Gc<crate::GlobalNamespace::MissionStage>;
        }
    }
}
