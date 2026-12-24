use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILobbyGameStateController")]
cordl_type! {
    #[il2cpp("", "ILobbyGameStateController", feature = "ILobbyGameStateController")]
    interface ILobbyGameStateController, contract = ILobbyGameStateController_Methods {
        implements {
            crate::GlobalNamespace::ILobbyGameStateControllerBase,
        }
        methods {
            virtual(41) fn ClearDisconnectedState();
            virtual(40) fn GetCurrentLevelIfGameStarted();
            virtual(42) fn GetGameStateAndConfigurationAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(44) fn IsCloseToStartGame() -> bool;
            virtual(43) fn PredictCountdownEndTime();
            virtual(39) fn StartListeningToGameStart();
            virtual(20) fn add_beforeSceneSwitchCallbackEvent(value: __il::Gc<crate::System::Action>);
            virtual(8) fn add_countdownCancelledEvent(value: __il::Gc<crate::System::Action>);
            virtual(6) fn add_countdownStartedEvent(value: __il::Gc<crate::System::Action>);
            virtual(4) fn add_gameStartCancelledEvent(value: __il::Gc<crate::System::Action>);
            virtual(2) fn add_gameStartedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>);
            virtual(16) fn add_levelDidGetDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            virtual(14) fn add_levelFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>);
            virtual(18) fn add_lobbyDisconnectedEvent(value: __il::Gc<crate::System::Action>);
            virtual(22) fn add_lobbyStateChangedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerLobbyState>>);
            virtual(26) fn add_playerMissingEntitlementsChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>);
            virtual(0) fn add_selectedLevelGameplaySetupDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>);
            virtual(10) fn add_songStillDownloadingEvent(value: __il::Gc<crate::System::Action>);
            virtual(24) fn add_startButtonEnabledEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::CannotStartGameReason>>);
            virtual(12) fn add_startTimeChangedEvent(value: __il::Gc<crate::System::Action>);
            virtual(30) fn get_cannotStartGameReason() -> crate::GlobalNamespace::CannotStartGameReason;
            virtual(33) fn get_countdownEndTime() -> i64;
            virtual(32) fn get_countdownStarted() -> bool;
            virtual(38) fn get_disconnectedReason() -> crate::GlobalNamespace::DisconnectedReason;
            virtual(37) fn get_isDisconnected() -> bool;
            virtual(34) fn get_levelStartInitiated() -> bool;
            virtual(36) fn get_predictedCountdownEndTime() -> i64;
            virtual(31) fn get_selectedLevelGameplaySetupData() -> __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>;
            virtual(35) fn get_startTime() -> i64;
            virtual(28) fn get_state() -> crate::GlobalNamespace::MultiplayerLobbyState;
            virtual(21) fn remove_beforeSceneSwitchCallbackEvent(value: __il::Gc<crate::System::Action>);
            virtual(9) fn remove_countdownCancelledEvent(value: __il::Gc<crate::System::Action>);
            virtual(7) fn remove_countdownStartedEvent(value: __il::Gc<crate::System::Action>);
            virtual(5) fn remove_gameStartCancelledEvent(value: __il::Gc<crate::System::Action>);
            virtual(3) fn remove_gameStartedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>);
            virtual(17) fn remove_levelDidGetDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            virtual(15) fn remove_levelFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>);
            virtual(19) fn remove_lobbyDisconnectedEvent(value: __il::Gc<crate::System::Action>);
            virtual(23) fn remove_lobbyStateChangedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerLobbyState>>);
            virtual(27) fn remove_playerMissingEntitlementsChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>);
            virtual(1) fn remove_selectedLevelGameplaySetupDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>);
            virtual(11) fn remove_songStillDownloadingEvent(value: __il::Gc<crate::System::Action>);
            virtual(25) fn remove_startButtonEnabledEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::CannotStartGameReason>>);
            virtual(13) fn remove_startTimeChangedEvent(value: __il::Gc<crate::System::Action>);
            virtual(29) fn set_state(value: crate::GlobalNamespace::MultiplayerLobbyState);
        }
    }
}
