use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayLevelSceneTransitionEvents")]
cordl_type! {
    #[il2cpp("", "GameplayLevelSceneTransitionEvents", feature = "GameplayLevelSceneTransitionEvents")]
    class GameplayLevelSceneTransitionEvents: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>,
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>,
            pub _missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>,
            pub anyGameplayLevelDidFinishEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleMissionLevelDidFinish(missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn HandleMultiplayerLevelDidDisconnect(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleMultiplayerLevelDidFinish(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            inst fn HandleStandardLevelDidFinish(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn InvokeAnyGameplayLevelDidFinish();
            ctor fn New(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>);
            inst fn _ctor(standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupData>) = ".ctor";
            inst fn add_anyGameplayLevelDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_anyGameplayLevelDidFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
