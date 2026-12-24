use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerInGameMenuController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerInGameMenuController", feature = "MultiplayerLocalActivePlayerInGameMenuController")]
    class MultiplayerLocalActivePlayerInGameMenuController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _inGameMenuViewController: __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerInGameMenuViewController>,
            pub _menuButtonTrigger: __il::Gc<crate::GlobalNamespace::IMenuButtonTrigger>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub didGiveUpEvent: __il::Gc<crate::System::Action>,
            pub requestsDisconnectEvent: __il::Gc<crate::System::Action>,
            pub _gameMenuIsShown: bool,
            pub _menuChangedStateTime: f32,
        }
        consts {
            kChangeStateDelay: f32 = 0.05f32;
        }
        methods {
            inst fn HandleInGameMenuViewControllerDidPressDisconnectButton();
            inst fn HandleInGameMenuViewControllerDidPressGiveUpButton();
            inst fn HandleInGameMenuViewControllerDidPressResumeButton();
            inst fn HandleMenuButtonTriggered();
            inst fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
            inst fn HideInGameMenu();
            ctor fn New();
            inst fn OnApplicationPause(pauseStatus: bool);
            inst fn OnDestroy();
            inst fn ShowInGameMenu();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_didGiveUpEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_requestsDisconnectEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_canChangeMenuState() -> bool;
            inst fn get_gameMenuIsShown() -> bool;
            inst fn remove_didGiveUpEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_requestsDisconnectEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
