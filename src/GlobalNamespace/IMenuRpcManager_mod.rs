use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMenuRpcManager")]
cordl_type! {
    #[il2cpp("", "IMenuRpcManager", feature = "IMenuRpcManager")]
    interface IMenuRpcManager, contract = IMenuRpcManager_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(99) fn CancelLevelStart();
            virtual(75) fn ClearRecommendedBeatmap();
            virtual(80) fn ClearRecommendedGameplayModifiers();
            virtual(101) fn GetCountdownEndTime();
            virtual(90) fn GetIsEntitledToLevel(levelId: __il::Gc<__il::Il2CppString>);
            virtual(87) fn GetIsInLobby();
            virtual(83) fn GetIsReady();
            virtual(85) fn GetIsStartButtonEnabled();
            virtual(93) fn GetMultiplayerGameState();
            virtual(95) fn GetOwnedSongPacks();
            virtual(71) fn GetPlayersPermissionConfiguration();
            virtual(74) fn GetRecommendedBeatmap();
            virtual(79) fn GetRecommendedGameplayModifiers();
            virtual(77) fn GetSelectedBeatmap();
            virtual(82) fn GetSelectedGameplayModifiers();
            virtual(98) fn GetStartedLevel();
            virtual(92) fn InvalidateLevelEntitlementStatuses();
            virtual(73) fn RecommendBeatmap(key: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>);
            virtual(78) fn RecommendGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            virtual(102) fn RequestKickPlayer(kickedPlayerId: __il::Gc<__il::Il2CppString>);
            virtual(91) fn SetIsEntitledToLevel(levelId: __il::Gc<__il::Il2CppString>, entitlementStatus: crate::GlobalNamespace::EntitlementsStatus);
            virtual(88) fn SetIsInLobby(isBack: bool);
            virtual(84) fn SetIsReady(isReady: bool);
            virtual(86) fn SetIsStartButtonEnabled(reason: crate::GlobalNamespace::CannotStartGameReason);
            virtual(94) fn SetMultiplayerGameState(lobbyState: crate::GlobalNamespace::MultiplayerGameState);
            virtual(96) fn SetOwnedSongPacks(songPackMask: crate::GlobalNamespace::SongPackMask);
            virtual(89) fn SetPlayersMissingEntitlementsToLevel(playersMissingEntitlements: __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>);
            virtual(72) fn SetPlayersPermissionConfiguration(permissions: __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>);
            virtual(76) fn SetSelectedBeatmap(key: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>);
            virtual(81) fn SetSelectedGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            virtual(100) fn SetStartGameTime(newTime: i64);
            virtual(97) fn StartLevel(beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, startTime: i64);
            virtual(61) fn add_cancelCountdownEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(39) fn add_cancelledLevelStartEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(9) fn add_clearRecommendedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(21) fn add_clearRecommendedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(13) fn add_clearSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(25) fn add_clearSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(49) fn add_getIsEntitledToLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(57) fn add_getIsInLobbyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(33) fn add_getIsReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(29) fn add_getIsStartButtonEnabledEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(45) fn add_getMultiplayerGameStateEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(67) fn add_getOwnedSongPacksEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(1) fn add_getPlayersPermissionConfigurationEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(7) fn add_getRecommendedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(19) fn add_getRecommendedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(15) fn add_getSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(27) fn add_getSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(43) fn add_getStartedLevelEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(55) fn add_levelEntitlementStatusesInvalidatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(5) fn add_recommendBeatmapEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>);
            virtual(17) fn add_recommendGameplayModifiersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            virtual(69) fn add_requestedKickPlayerEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(63) fn add_setCountdownEndTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            virtual(53) fn add_setIsEntitledToLevelEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementsStatus>>);
            virtual(59) fn add_setIsInLobbyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>);
            virtual(35) fn add_setIsReadyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>);
            virtual(31) fn add_setIsStartButtonEnabledEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::CannotStartGameReason>>);
            virtual(47) fn add_setMultiplayerGameStateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::MultiplayerGameState>>);
            virtual(65) fn add_setOwnedSongPacksEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::SongPackMask>>);
            virtual(51) fn add_setPlayersMissingEntitlementsToLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>);
            virtual(3) fn add_setPlayersPermissionConfigurationEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>>>);
            virtual(11) fn add_setSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>);
            virtual(23) fn add_setSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            virtual(37) fn add_setStartGameTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            virtual(41) fn add_startedLevelEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>, i64>>);
            virtual(0) fn get_syncTime() -> i64;
            virtual(62) fn remove_cancelCountdownEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(40) fn remove_cancelledLevelStartEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(10) fn remove_clearRecommendedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(22) fn remove_clearRecommendedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(14) fn remove_clearSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(26) fn remove_clearSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(50) fn remove_getIsEntitledToLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(58) fn remove_getIsInLobbyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(34) fn remove_getIsReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(30) fn remove_getIsStartButtonEnabledEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(46) fn remove_getMultiplayerGameStateEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(68) fn remove_getOwnedSongPacksEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(2) fn remove_getPlayersPermissionConfigurationEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(8) fn remove_getRecommendedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(20) fn remove_getRecommendedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(16) fn remove_getSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(28) fn remove_getSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(44) fn remove_getStartedLevelEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(56) fn remove_levelEntitlementStatusesInvalidatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(6) fn remove_recommendBeatmapEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>);
            virtual(18) fn remove_recommendGameplayModifiersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            virtual(70) fn remove_requestedKickPlayerEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(64) fn remove_setCountdownEndTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            virtual(54) fn remove_setIsEntitledToLevelEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementsStatus>>);
            virtual(60) fn remove_setIsInLobbyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>);
            virtual(36) fn remove_setIsReadyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>);
            virtual(32) fn remove_setIsStartButtonEnabledEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::CannotStartGameReason>>);
            virtual(48) fn remove_setMultiplayerGameStateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::MultiplayerGameState>>);
            virtual(66) fn remove_setOwnedSongPacksEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::SongPackMask>>);
            virtual(52) fn remove_setPlayersMissingEntitlementsToLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>);
            virtual(4) fn remove_setPlayersPermissionConfigurationEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>>>);
            virtual(12) fn remove_setSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>);
            virtual(24) fn remove_setSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            virtual(38) fn remove_setStartGameTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            virtual(42) fn remove_startedLevelEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>, i64>>);
        }
    }
}
