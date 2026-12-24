use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelAnalytics")]
cordl_type! {
    #[il2cpp("", "MissionLevelAnalytics", feature = "MissionLevelAnalytics")]
    class MissionLevelAnalytics: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _gameplayEventsDispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>,
        }
        consts {
            kDefaultMissionObjectiveResultsMask: u8 = 255u8;
        }
        methods {
            inst fn HandleMissionLevelDidFinishEvent(missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
