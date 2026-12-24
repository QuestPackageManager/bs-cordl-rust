use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerFacade")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerFacade", feature = "MultiplayerLocalActivePlayerFacade")]
    class MultiplayerLocalActivePlayerFacade: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IMultiplayerLevelEndActionsListener,
            crate::GlobalNamespace::IMultiplayerLevelEndActionsPublisher,
            crate::GlobalNamespace::IStartSeekSongControllerProvider,
        }
        fields {
            pub _activeOnlyGameObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _outroAnimator: __il::Gc<crate::UnityEngine::GameObject>,
            pub _songController: __il::Gc<crate::GlobalNamespace::IStartSeekSongController>,
            pub _introAnimator: __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerIntroAnimator>,
            pub _gameSongController: __il::Gc<crate::GlobalNamespace::GameSongController>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
            pub _beatmapCallbacksUpdater: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksUpdater>,
            pub playerWillBeInactivatedEvent: __il::Gc<crate::System::Action>,
            pub playerDidFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>,
            pub playerNetworkDidFailedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>,
        }
        types {
            #[cfg(feature = "MultiplayerLocalActivePlayerFacade+Factory")]
            pub Factory = crate::GlobalNamespace::MultiplayerLocalActivePlayerFacade_Factory;
        }
        methods {
            inst fn InactivatePlayer();
            ctor fn New();
            inst fn PauseSpawning();
            inst fn ReportPlayerDidFinish(results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn ReportPlayerNetworkDidFailed(results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn ResumeSpawning();
            inst fn __ForceStopSong();
            inst fn __GetActiveOnlyGameObjects() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>;
            inst fn _ctor() = ".ctor";
            inst fn add_playerDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn add_playerNetworkDidFailedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn add_playerWillBeInactivatedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_currentLocalPlayerLevelCompletionResult() -> __il::Gc<crate::GlobalNamespace::LevelCompletionResults>;
            inst fn get_introAnimator() -> __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerIntroAnimator>;
            inst fn get_outroAnimator() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_songController() -> __il::Gc<crate::GlobalNamespace::IStartSeekSongController>;
            inst fn remove_playerDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn remove_playerNetworkDidFailedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn remove_playerWillBeInactivatedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerFacade+Factory")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerFacade/Factory", feature = "MultiplayerLocalActivePlayerFacade+Factory")]
    class MultiplayerLocalActivePlayerFacade_Factory: crate::Zenject::PlaceholderFactory_2<crate::GlobalNamespace::MultiplayerPlayerStartState, __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerFacade>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
