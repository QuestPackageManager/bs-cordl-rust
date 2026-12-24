use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalInactivePlayerFacade")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactivePlayerFacade", feature = "MultiplayerLocalInactivePlayerFacade")]
    class MultiplayerLocalInactivePlayerFacade: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IMultiplayerLevelEndActionsListener,
            crate::GlobalNamespace::IMultiplayerLevelEndActionsPublisher,
            crate::GlobalNamespace::IStartSeekSongControllerProvider,
        }
        fields {
            pub _inactivePlayerSongSyncController: __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerSongSyncController>,
            pub _spectatorController: __il::Gc<crate::GlobalNamespace::MultiplayerSpectatorController>,
            pub _introAnimator: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub _outroAnimator: __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerOutroAnimator>,
            pub playerDidFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>,
            pub playerNetworkDidFailedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>,
        }
        types {
            #[cfg(feature = "MultiplayerLocalInactivePlayerFacade+Factory")]
            pub Factory = crate::GlobalNamespace::MultiplayerLocalInactivePlayerFacade_Factory;
        }
        methods {
            ctor fn New();
            inst fn ReportPlayerDidFinish(results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn ReportPlayerNetworkDidFailed(results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn _ctor() = ".ctor";
            inst fn add_playerDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn add_playerNetworkDidFailedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn get_introAnimator() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_introPlayableDirector() -> __il::Gc<crate::UnityEngine::Playables::PlayableDirector>;
            inst fn get_outroAnimator() -> __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerOutroAnimator>;
            inst fn get_songController() -> __il::Gc<crate::GlobalNamespace::IStartSeekSongController>;
            inst fn get_spectatorController() -> __il::Gc<crate::GlobalNamespace::MultiplayerSpectatorController>;
            inst fn remove_playerDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn remove_playerNetworkDidFailedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLocalInactivePlayerFacade+Factory")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactivePlayerFacade/Factory", feature = "MultiplayerLocalInactivePlayerFacade+Factory")]
    class MultiplayerLocalInactivePlayerFacade_Factory: crate::Zenject::PlaceholderFactory_2<crate::GlobalNamespace::MultiplayerPlayerStartState, __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerFacade>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
