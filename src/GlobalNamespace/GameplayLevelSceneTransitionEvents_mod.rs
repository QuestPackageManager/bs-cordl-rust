use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayLevelSceneTransitionEvents")]
cordl_type! {
    #[il2cpp("", "GameplayLevelSceneTransitionEvents", feature = "GameplayLevelSceneTransitionEvents")]
    class GameplayLevelSceneTransitionEvents: __il::Il2CppObject {
        fields {
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>,
            pub _missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>,
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>,
            pub anyGameplayLevelDidFinishEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            virtual(1) fn Finalize();
            inst fn HandleMissionLevelDidFinish(missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn HandleMultiplayerLevelDidDisconnect(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleMultiplayerLevelDidFinish(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            inst fn HandleStandardLevelDidFinish(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn InvokeAnyGameplayLevelDidFinish();
            ctor fn New(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>);
            inst fn _ctor(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>, multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>) = ".ctor";
            inst fn add_anyGameplayLevelDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_anyGameplayLevelDidFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
