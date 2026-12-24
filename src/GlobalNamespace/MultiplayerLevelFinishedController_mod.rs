use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelFinishedController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelFinishedController", feature = "MultiplayerLevelFinishedController")]
    class MultiplayerLevelFinishedController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _levelEndActionsPublisher: __il::Gc<crate::GlobalNamespace::IMultiplayerLevelEndActionsPublisher>,
            pub _rpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _beatmapBasicData: __il::Gc<crate::GlobalNamespace::BeatmapBasicData>,
            pub allResultsCollectedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>, __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>>>,
            pub _otherPlayersCompletionResults: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>,
            pub _localPlayerResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>,
            pub _gameFinishReported: bool,
            pub _sceneLoadTime: f32,
        }
        consts {
            kMinSceneDuration: f32 = 2f32;
        }
        methods {
            inst fn HandlePlayerDidFinish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn HandlePlayerNetworkDidFailed(levelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn HandleRpcLevelFinished(userId: __il::Gc<__il::Il2CppString>, results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn StartLevelFinished(localPlayerResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn add_allResultsCollectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>, __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>>>);
            inst fn get_gameResultsReady() -> bool;
            inst fn get_localPlayerResults() -> __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>;
            inst fn get_otherPlayersCompletionResults() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>;
            inst fn remove_allResultsCollectedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>, __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>>>);
        }
    }
}
