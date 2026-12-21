use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerGameplayManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerGameplayManager", feature = "MultiplayerLocalActivePlayerGameplayManager")]
    class MultiplayerLocalActivePlayerGameplayManager: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _gameSongController: __il::Gc<crate::GlobalNamespace::GameSongController>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _multiplayerLevelEndActions: __il::Gc<crate::GlobalNamespace::IMultiplayerLevelEndActionsListener>,
            pub _prepareLevelCompletionResults: __il::Gc<crate::GlobalNamespace::PrepareLevelCompletionResults>,
            pub _gameEnergyCounter: __il::Gc<crate::GlobalNamespace::GameEnergyCounter>,
            pub _inGameMenuController: __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerInGameMenuController>,
            pub _platformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _disconnectHelper: __il::Gc<crate::GlobalNamespace::MultiplayerLocalPlayerDisconnectHelper>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _initData: __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerGameplayManager_InitData>,
            pub _levelFinishedOrQuit: bool,
        }
        types {
            #[cfg(feature = "MultiplayerLocalActivePlayerGameplayManager+InitData")]
            pub InitData = crate::GlobalNamespace::MultiplayerLocalActivePlayerGameplayManager_InitData;
        }
        methods {
            inst fn HandleGameEnergyDidReach0();
            inst fn HandleHmdUnmounted();
            inst fn HandleInGameMenuControllerDidGiveUp();
            inst fn HandleInGameMenuControllerRequestsDisconnect();
            inst fn HandleInputFocusCaptured();
            inst fn HandleInputFocusReleased();
            inst fn HandleSongDidFinish();
            inst fn HandleVrFocusWasCapturedEvent();
            ctor fn New();
            inst fn OnApplicationFocus(hasFocus: bool);
            inst fn OnDisable();
            inst fn PerformPlayerFail();
            inst fn PerformPlayerGivenUp();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerGameplayManager+InitData")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerGameplayManager/InitData", feature = "MultiplayerLocalActivePlayerGameplayManager+InitData")]
    class MultiplayerLocalActivePlayerGameplayManager_InitData: __il::Il2CppObject {
        fields {
            pub continueGameplayWith0Energy: bool,
        }
        methods {
            ctor fn New(continueGameplayWith0Energy: bool);
            inst fn _ctor(continueGameplayWith0Energy: bool) = ".ctor";
        }
    }
}
