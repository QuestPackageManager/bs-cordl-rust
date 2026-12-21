use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuRpcManager")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager", feature = "MenuRpcManager")]
    class MenuRpcManager: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMenuRpcManager,
            crate::System::IDisposable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _rpcHandler: __il::Gc<crate::GlobalNamespace::RpcHandler_3<crate::GlobalNamespace::NetworkMessageType, crate::GlobalNamespace::MenuRpcManager_RpcType, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub getPlayersPermissionConfigurationEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setPlayersPermissionConfigurationEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>>>,
            pub setPlayersMissingEntitlementsToLevelEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>,
            pub getIsEntitledToLevelEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub setIsEntitledToLevelEvent: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementsStatus>>,
            pub levelEntitlementStatusesInvalidatedEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub selectedLevelPackEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub setSelectedBeatmapEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>,
            pub clearSelectedBeatmapEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getSelectedBeatmapEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub recommendBeatmapEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>,
            pub clearRecommendedBeatmapEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getRecommendedBeatmapEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setSelectedGameplayModifiersEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>,
            pub clearSelectedGameplayModifiersEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getSelectedGameplayModifiersEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub recommendGameplayModifiersEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>,
            pub clearRecommendedGameplayModifiersEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getRecommendedGameplayModifiersEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getIsStartButtonEnabledEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setIsStartButtonEnabledEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::CannotStartGameReason>>,
            pub levelLoadErrorEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub levelLoadSuccessEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub startedLevelEvent: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>, i64>>,
            pub getStartedLevelEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getMultiplayerGameStateEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setMultiplayerGameStateEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::MultiplayerGameState>>,
            pub cancelCountdownEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setCountdownEndTimeEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>,
            pub getCountdownEndTimeEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub cancelledLevelStartEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getIsReadyEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setIsReadyEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>,
            pub setStartGameTimeEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>,
            pub cancelStartGameTimeEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getIsInLobbyEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setIsInLobbyEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>,
            pub getOwnedSongPacksEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setOwnedSongPacksEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::SongPackMask>>,
            pub requestedKickPlayerEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
        }
        consts {
            kMenuState: &'static str = "in_menu";
        }
        types {
            #[cfg(feature = "MenuRpcManager+CancelCountdownRpc")]
            pub CancelCountdownRpc = crate::GlobalNamespace::MenuRpcManager_CancelCountdownRpc;
            #[cfg(feature = "MenuRpcManager+CancelLevelStartRpc")]
            pub CancelLevelStartRpc = crate::GlobalNamespace::MenuRpcManager_CancelLevelStartRpc;
            #[cfg(feature = "MenuRpcManager+CancelStartGameTimeRpc")]
            pub CancelStartGameTimeRpc = crate::GlobalNamespace::MenuRpcManager_CancelStartGameTimeRpc;
            #[cfg(feature = "MenuRpcManager+ClearRecommendedBeatmapRpc")]
            pub ClearRecommendedBeatmapRpc = crate::GlobalNamespace::MenuRpcManager_ClearRecommendedBeatmapRpc;
            #[cfg(feature = "MenuRpcManager+ClearRecommendedGameplayModifiersRpc")]
            pub ClearRecommendedGameplayModifiersRpc = crate::GlobalNamespace::MenuRpcManager_ClearRecommendedGameplayModifiersRpc;
            #[cfg(feature = "MenuRpcManager+ClearSelectedBeatmapRpc")]
            pub ClearSelectedBeatmapRpc = crate::GlobalNamespace::MenuRpcManager_ClearSelectedBeatmapRpc;
            #[cfg(feature = "MenuRpcManager+ClearSelectedGameplayModifiersRpc")]
            pub ClearSelectedGameplayModifiersRpc = crate::GlobalNamespace::MenuRpcManager_ClearSelectedGameplayModifiersRpc;
            #[cfg(feature = "MenuRpcManager+GetCountdownEndTimeRpc")]
            pub GetCountdownEndTimeRpc = crate::GlobalNamespace::MenuRpcManager_GetCountdownEndTimeRpc;
            #[cfg(feature = "MenuRpcManager+GetIsEntitledToLevelRpc")]
            pub GetIsEntitledToLevelRpc = crate::GlobalNamespace::MenuRpcManager_GetIsEntitledToLevelRpc;
            #[cfg(feature = "MenuRpcManager+GetIsInLobbyRpc")]
            pub GetIsInLobbyRpc = crate::GlobalNamespace::MenuRpcManager_GetIsInLobbyRpc;
            #[cfg(feature = "MenuRpcManager+GetIsReadyRpc")]
            pub GetIsReadyRpc = crate::GlobalNamespace::MenuRpcManager_GetIsReadyRpc;
            #[cfg(feature = "MenuRpcManager+GetIsStartButtonEnabledRpc")]
            pub GetIsStartButtonEnabledRpc = crate::GlobalNamespace::MenuRpcManager_GetIsStartButtonEnabledRpc;
            #[cfg(feature = "MenuRpcManager+GetMultiplayerGameStateRpc")]
            pub GetMultiplayerGameStateRpc = crate::GlobalNamespace::MenuRpcManager_GetMultiplayerGameStateRpc;
            #[cfg(feature = "MenuRpcManager+GetOwnedSongPacksRpc")]
            pub GetOwnedSongPacksRpc = crate::GlobalNamespace::MenuRpcManager_GetOwnedSongPacksRpc;
            #[cfg(feature = "MenuRpcManager+GetPlayersPermissionConfigurationRpc")]
            pub GetPlayersPermissionConfigurationRpc = crate::GlobalNamespace::MenuRpcManager_GetPlayersPermissionConfigurationRpc;
            #[cfg(feature = "MenuRpcManager+GetRecommendedBeatmapRpc")]
            pub GetRecommendedBeatmapRpc = crate::GlobalNamespace::MenuRpcManager_GetRecommendedBeatmapRpc;
            #[cfg(feature = "MenuRpcManager+GetRecommendedGameplayModifiersRpc")]
            pub GetRecommendedGameplayModifiersRpc = crate::GlobalNamespace::MenuRpcManager_GetRecommendedGameplayModifiersRpc;
            #[cfg(feature = "MenuRpcManager+GetSelectedBeatmapRpc")]
            pub GetSelectedBeatmapRpc = crate::GlobalNamespace::MenuRpcManager_GetSelectedBeatmapRpc;
            #[cfg(feature = "MenuRpcManager+GetSelectedGameplayModifiersRpc")]
            pub GetSelectedGameplayModifiersRpc = crate::GlobalNamespace::MenuRpcManager_GetSelectedGameplayModifiersRpc;
            #[cfg(feature = "MenuRpcManager+GetStartedLevelRpc")]
            pub GetStartedLevelRpc = crate::GlobalNamespace::MenuRpcManager_GetStartedLevelRpc;
            #[cfg(feature = "MenuRpcManager+InvalidateLevelEntitlementStatusesRpc")]
            pub InvalidateLevelEntitlementStatusesRpc = crate::GlobalNamespace::MenuRpcManager_InvalidateLevelEntitlementStatusesRpc;
            #[cfg(feature = "MenuRpcManager+LevelLoadErrorRpc")]
            pub LevelLoadErrorRpc = crate::GlobalNamespace::MenuRpcManager_LevelLoadErrorRpc;
            #[cfg(feature = "MenuRpcManager+LevelLoadSuccessRpc")]
            pub LevelLoadSuccessRpc = crate::GlobalNamespace::MenuRpcManager_LevelLoadSuccessRpc;
            #[cfg(feature = "MenuRpcManager+RecommendBeatmapRpc")]
            pub RecommendBeatmapRpc = crate::GlobalNamespace::MenuRpcManager_RecommendBeatmapRpc;
            #[cfg(feature = "MenuRpcManager+RecommendGameplayModifiersRpc")]
            pub RecommendGameplayModifiersRpc = crate::GlobalNamespace::MenuRpcManager_RecommendGameplayModifiersRpc;
            #[cfg(feature = "MenuRpcManager+RequestKickPlayerRpc")]
            pub RequestKickPlayerRpc = crate::GlobalNamespace::MenuRpcManager_RequestKickPlayerRpc;
            #[cfg(feature = "MenuRpcManager+RpcType")]
            pub RpcType = crate::GlobalNamespace::MenuRpcManager_RpcType;
            #[cfg(feature = "MenuRpcManager+SelectLevelPackRpc")]
            pub SelectLevelPackRpc = crate::GlobalNamespace::MenuRpcManager_SelectLevelPackRpc;
            #[cfg(feature = "MenuRpcManager+SetCountdownEndTimeRpc")]
            pub SetCountdownEndTimeRpc = crate::GlobalNamespace::MenuRpcManager_SetCountdownEndTimeRpc;
            #[cfg(feature = "MenuRpcManager+SetIsEntitledToLevelRpc")]
            pub SetIsEntitledToLevelRpc = crate::GlobalNamespace::MenuRpcManager_SetIsEntitledToLevelRpc;
            #[cfg(feature = "MenuRpcManager+SetIsInLobbyRpc")]
            pub SetIsInLobbyRpc = crate::GlobalNamespace::MenuRpcManager_SetIsInLobbyRpc;
            #[cfg(feature = "MenuRpcManager+SetIsReadyRpc")]
            pub SetIsReadyRpc = crate::GlobalNamespace::MenuRpcManager_SetIsReadyRpc;
            #[cfg(feature = "MenuRpcManager+SetIsStartButtonEnabledRpc")]
            pub SetIsStartButtonEnabledRpc = crate::GlobalNamespace::MenuRpcManager_SetIsStartButtonEnabledRpc;
            #[cfg(feature = "MenuRpcManager+SetMultiplayerGameStateRpc")]
            pub SetMultiplayerGameStateRpc = crate::GlobalNamespace::MenuRpcManager_SetMultiplayerGameStateRpc;
            #[cfg(feature = "MenuRpcManager+SetOwnedSongPacksRpc")]
            pub SetOwnedSongPacksRpc = crate::GlobalNamespace::MenuRpcManager_SetOwnedSongPacksRpc;
            #[cfg(feature = "MenuRpcManager+SetPlayersMissingEntitlementsToLevelRpc")]
            pub SetPlayersMissingEntitlementsToLevelRpc = crate::GlobalNamespace::MenuRpcManager_SetPlayersMissingEntitlementsToLevelRpc;
            #[cfg(feature = "MenuRpcManager+SetPlayersPermissionConfigurationRpc")]
            pub SetPlayersPermissionConfigurationRpc = crate::GlobalNamespace::MenuRpcManager_SetPlayersPermissionConfigurationRpc;
            #[cfg(feature = "MenuRpcManager+SetSelectedBeatmapRpc")]
            pub SetSelectedBeatmapRpc = crate::GlobalNamespace::MenuRpcManager_SetSelectedBeatmapRpc;
            #[cfg(feature = "MenuRpcManager+SetSelectedGameplayModifiersRpc")]
            pub SetSelectedGameplayModifiersRpc = crate::GlobalNamespace::MenuRpcManager_SetSelectedGameplayModifiersRpc;
            #[cfg(feature = "MenuRpcManager+SetStartGameTimeRpc")]
            pub SetStartGameTimeRpc = crate::GlobalNamespace::MenuRpcManager_SetStartGameTimeRpc;
            #[cfg(feature = "MenuRpcManager+StartLevelRpc")]
            pub StartLevelRpc = crate::GlobalNamespace::MenuRpcManager_StartLevelRpc;
        }
        methods {
            inst fn CancelCountdown();
            inst fn CancelLevelStart();
            inst fn CancelStartGameTime();
            inst fn ClearRecommendedBeatmap();
            inst fn ClearRecommendedGameplayModifiers();
            inst fn ClearSelectedBeatmap();
            inst fn ClearSelectedGameplayModifiers();
            inst fn Dispose();
            inst fn EnabledForPlayer(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> bool;
            inst fn GetCountdownEndTime();
            inst fn GetIsEntitledToLevel(levelId: __il::Gc<__il::Il2CppString>);
            inst fn GetIsInLobby();
            inst fn GetIsReady();
            inst fn GetIsStartButtonEnabled();
            inst fn GetMultiplayerGameState();
            inst fn GetOwnedSongPacks();
            inst fn GetPlayersPermissionConfiguration();
            inst fn GetRecommendedBeatmap();
            inst fn GetRecommendedGameplayModifiers();
            inst fn GetSelectedBeatmap();
            inst fn GetSelectedGameplayModifiers();
            inst fn GetStartedLevel();
            inst fn InvalidateLevelEntitlementStatuses();
            inst fn InvokeCancelCountdown(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeCancelLevelStart(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeCancelStartGameCountdown(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeClearRecommendedBeatmap(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeClearRecommendedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeClearSelectedBeatmap(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeClearSelectedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetCountdownEndTime(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetIsEntitledToLevel(userId: __il::Gc<__il::Il2CppString>, levelId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetIsInLobby(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetIsReady(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetIsStartButtonEnabled(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetMultiplayerGameState(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetOwnedSongPacks(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetPlayersPermissionConfiguration(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetRecommendedBeatmap(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetRecommendedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetSelectedBeatmapRpc(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetSelectedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetStartedLevel(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeKickPlayer(userId: __il::Gc<__il::Il2CppString>, kickedPlayerId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeLevelEntitlementStatusesInvalidated(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeLevelLoadError(userId: __il::Gc<__il::Il2CppString>, levelId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeLevelLoadSuccess(userId: __il::Gc<__il::Il2CppString>, levelId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeOnSelectedLevelPackEvent(userId: __il::Gc<__il::Il2CppString>, levelPackId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeRecommendBeatmap(userId: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>);
            inst fn InvokeRecommendGameplayModifiers(userId: __il::Gc<__il::Il2CppString>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn InvokeSetCountdownEndTime(userId: __il::Gc<__il::Il2CppString>, newTime: i64);
            inst fn InvokeSetIsEntitledToLevel(userId: __il::Gc<__il::Il2CppString>, levelId: __il::Gc<__il::Il2CppString>, entitlementStatus: i32);
            inst fn InvokeSetIsInLobby(userId: __il::Gc<__il::Il2CppString>, isBack: bool);
            inst fn InvokeSetIsReady(userId: __il::Gc<__il::Il2CppString>, isReady: bool);
            inst fn InvokeSetIsStartButtonEnabled(userId: __il::Gc<__il::Il2CppString>, reason: crate::GlobalNamespace::CannotStartGameReason);
            inst fn InvokeSetMultiplayerGameState(userId: __il::Gc<__il::Il2CppString>, lobbyState: crate::GlobalNamespace::MultiplayerGameState);
            inst fn InvokeSetOwnedSongPacks(userId: __il::Gc<__il::Il2CppString>, songPackMask: crate::GlobalNamespace::SongPackMask);
            inst fn InvokeSetPlayersMissingEntitlementsToLevelRpc(userId: __il::Gc<__il::Il2CppString>, playersMissingEntitlements: __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>);
            inst fn InvokeSetPlayersPermissionConfiguration(userId: __il::Gc<__il::Il2CppString>, playersPermissionConfiguration: __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>);
            inst fn InvokeSetSelectedBeatmap(userId: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>);
            inst fn InvokeSetSelectedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn InvokeSetStartGameCountdown(userId: __il::Gc<__il::Il2CppString>, newTime: i64);
            inst fn InvokeStartLevel(userId: __il::Gc<__il::Il2CppString>, beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, startTime: i64);
            inst fn LevelLoadError(levelId: __il::Gc<__il::Il2CppString>);
            inst fn LevelLoadSuccess(levelId: __il::Gc<__il::Il2CppString>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            inst fn RecommendBeatmap(key: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>);
            inst fn RecommendGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn RequestKickPlayer(kickedPlayerId: __il::Gc<__il::Il2CppString>);
            inst fn SelectLevelPack(levelPackId: __il::Gc<__il::Il2CppString>);
            inst fn SetCountdownEndTime(newTime: i64);
            inst fn SetIsEntitledToLevel(levelId: __il::Gc<__il::Il2CppString>, entitlementStatus: crate::GlobalNamespace::EntitlementsStatus);
            inst fn SetIsInLobby(isBack: bool);
            inst fn SetIsReady(isReady: bool);
            inst fn SetIsStartButtonEnabled(reason: crate::GlobalNamespace::CannotStartGameReason);
            inst fn SetMultiplayerGameState(lobbyState: crate::GlobalNamespace::MultiplayerGameState);
            inst fn SetOwnedSongPacks(songPackMask: crate::GlobalNamespace::SongPackMask);
            inst fn SetPlayersMissingEntitlementsToLevel(playersMissingEntitlements: __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>);
            inst fn SetPlayersPermissionConfiguration(playersPermissionConfiguration: __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>);
            inst fn SetSelectedBeatmap(key: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>);
            inst fn SetSelectedGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn SetStartGameTime(newTime: i64);
            inst fn StartLevel(beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, startTime: i64);
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
            inst fn add_cancelCountdownEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_cancelStartGameTimeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_cancelledLevelStartEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_clearRecommendedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_clearRecommendedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_clearSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_clearSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getCountdownEndTimeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getIsEntitledToLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn add_getIsInLobbyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getIsReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getIsStartButtonEnabledEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getMultiplayerGameStateEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getOwnedSongPacksEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getPlayersPermissionConfigurationEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getRecommendedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getRecommendedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getStartedLevelEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_levelEntitlementStatusesInvalidatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_levelLoadErrorEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn add_levelLoadSuccessEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn add_recommendBeatmapEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>);
            inst fn add_recommendGameplayModifiersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            inst fn add_requestedKickPlayerEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn add_selectedLevelPackEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn add_setCountdownEndTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            inst fn add_setIsEntitledToLevelEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementsStatus>>);
            inst fn add_setIsInLobbyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>);
            inst fn add_setIsReadyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>);
            inst fn add_setIsStartButtonEnabledEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::CannotStartGameReason>>);
            inst fn add_setMultiplayerGameStateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::MultiplayerGameState>>);
            inst fn add_setOwnedSongPacksEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::SongPackMask>>);
            inst fn add_setPlayersMissingEntitlementsToLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>);
            inst fn add_setPlayersPermissionConfigurationEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>>>);
            inst fn add_setSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>);
            inst fn add_setSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            inst fn add_setStartGameTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            inst fn add_startedLevelEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>, i64>>);
            inst fn get_enabled() -> bool;
            inst fn get_enabledForAllPlayers() -> bool;
            inst fn get_multiplayerSessionManager() -> __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>;
            inst fn get_syncTime() -> i64;
            inst fn remove_cancelCountdownEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_cancelStartGameTimeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_cancelledLevelStartEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_clearRecommendedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_clearRecommendedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_clearSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_clearSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getCountdownEndTimeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getIsEntitledToLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_getIsInLobbyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getIsReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getIsStartButtonEnabledEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getMultiplayerGameStateEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getOwnedSongPacksEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getPlayersPermissionConfigurationEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getRecommendedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getRecommendedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getStartedLevelEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_levelEntitlementStatusesInvalidatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_levelLoadErrorEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_levelLoadSuccessEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_recommendBeatmapEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>);
            inst fn remove_recommendGameplayModifiersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            inst fn remove_requestedKickPlayerEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_selectedLevelPackEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_setCountdownEndTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            inst fn remove_setIsEntitledToLevelEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementsStatus>>);
            inst fn remove_setIsInLobbyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>);
            inst fn remove_setIsReadyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, bool>>);
            inst fn remove_setIsStartButtonEnabledEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::CannotStartGameReason>>);
            inst fn remove_setMultiplayerGameStateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::MultiplayerGameState>>);
            inst fn remove_setOwnedSongPacksEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::SongPackMask>>);
            inst fn remove_setPlayersMissingEntitlementsToLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>);
            inst fn remove_setPlayersPermissionConfigurationEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>>>);
            inst fn remove_setSelectedBeatmapEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>>>);
            inst fn remove_setSelectedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            inst fn remove_setStartGameTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            inst fn remove_startedLevelEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>, i64>>);
            inst fn set_enabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+CancelCountdownRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/CancelCountdownRpc", feature = "MenuRpcManager+CancelCountdownRpc")]
    class MenuRpcManager_CancelCountdownRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+CancelLevelStartRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/CancelLevelStartRpc", feature = "MenuRpcManager+CancelLevelStartRpc")]
    class MenuRpcManager_CancelLevelStartRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+CancelStartGameTimeRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/CancelStartGameTimeRpc", feature = "MenuRpcManager+CancelStartGameTimeRpc")]
    class MenuRpcManager_CancelStartGameTimeRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+ClearRecommendedBeatmapRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/ClearRecommendedBeatmapRpc", feature = "MenuRpcManager+ClearRecommendedBeatmapRpc")]
    class MenuRpcManager_ClearRecommendedBeatmapRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+ClearRecommendedGameplayModifiersRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/ClearRecommendedGameplayModifiersRpc", feature = "MenuRpcManager+ClearRecommendedGameplayModifiersRpc")]
    class MenuRpcManager_ClearRecommendedGameplayModifiersRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+ClearSelectedBeatmapRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/ClearSelectedBeatmapRpc", feature = "MenuRpcManager+ClearSelectedBeatmapRpc")]
    class MenuRpcManager_ClearSelectedBeatmapRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+ClearSelectedGameplayModifiersRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/ClearSelectedGameplayModifiersRpc", feature = "MenuRpcManager+ClearSelectedGameplayModifiersRpc")]
    class MenuRpcManager_ClearSelectedGameplayModifiersRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetCountdownEndTimeRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetCountdownEndTimeRpc", feature = "MenuRpcManager+GetCountdownEndTimeRpc")]
    class MenuRpcManager_GetCountdownEndTimeRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetIsEntitledToLevelRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetIsEntitledToLevelRpc", feature = "MenuRpcManager+GetIsEntitledToLevelRpc")]
    class MenuRpcManager_GetIsEntitledToLevelRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetIsInLobbyRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetIsInLobbyRpc", feature = "MenuRpcManager+GetIsInLobbyRpc")]
    class MenuRpcManager_GetIsInLobbyRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetIsReadyRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetIsReadyRpc", feature = "MenuRpcManager+GetIsReadyRpc")]
    class MenuRpcManager_GetIsReadyRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetIsStartButtonEnabledRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetIsStartButtonEnabledRpc", feature = "MenuRpcManager+GetIsStartButtonEnabledRpc")]
    class MenuRpcManager_GetIsStartButtonEnabledRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetMultiplayerGameStateRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetMultiplayerGameStateRpc", feature = "MenuRpcManager+GetMultiplayerGameStateRpc")]
    class MenuRpcManager_GetMultiplayerGameStateRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetOwnedSongPacksRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetOwnedSongPacksRpc", feature = "MenuRpcManager+GetOwnedSongPacksRpc")]
    class MenuRpcManager_GetOwnedSongPacksRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetPlayersPermissionConfigurationRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetPlayersPermissionConfigurationRpc", feature = "MenuRpcManager+GetPlayersPermissionConfigurationRpc")]
    class MenuRpcManager_GetPlayersPermissionConfigurationRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetRecommendedBeatmapRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetRecommendedBeatmapRpc", feature = "MenuRpcManager+GetRecommendedBeatmapRpc")]
    class MenuRpcManager_GetRecommendedBeatmapRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetRecommendedGameplayModifiersRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetRecommendedGameplayModifiersRpc", feature = "MenuRpcManager+GetRecommendedGameplayModifiersRpc")]
    class MenuRpcManager_GetRecommendedGameplayModifiersRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetSelectedBeatmapRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetSelectedBeatmapRpc", feature = "MenuRpcManager+GetSelectedBeatmapRpc")]
    class MenuRpcManager_GetSelectedBeatmapRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetSelectedGameplayModifiersRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetSelectedGameplayModifiersRpc", feature = "MenuRpcManager+GetSelectedGameplayModifiersRpc")]
    class MenuRpcManager_GetSelectedGameplayModifiersRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+GetStartedLevelRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/GetStartedLevelRpc", feature = "MenuRpcManager+GetStartedLevelRpc")]
    class MenuRpcManager_GetStartedLevelRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+InvalidateLevelEntitlementStatusesRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/InvalidateLevelEntitlementStatusesRpc", feature = "MenuRpcManager+InvalidateLevelEntitlementStatusesRpc")]
    class MenuRpcManager_InvalidateLevelEntitlementStatusesRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+LevelLoadErrorRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/LevelLoadErrorRpc", feature = "MenuRpcManager+LevelLoadErrorRpc")]
    class MenuRpcManager_LevelLoadErrorRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+LevelLoadSuccessRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/LevelLoadSuccessRpc", feature = "MenuRpcManager+LevelLoadSuccessRpc")]
    class MenuRpcManager_LevelLoadSuccessRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+RecommendBeatmapRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/RecommendBeatmapRpc", feature = "MenuRpcManager+RecommendBeatmapRpc")]
    class MenuRpcManager_RecommendBeatmapRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+RecommendGameplayModifiersRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/RecommendGameplayModifiersRpc", feature = "MenuRpcManager+RecommendGameplayModifiersRpc")]
    class MenuRpcManager_RecommendGameplayModifiersRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+RequestKickPlayerRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/RequestKickPlayerRpc", feature = "MenuRpcManager+RequestKickPlayerRpc")]
    class MenuRpcManager_RequestKickPlayerRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+RpcType")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/RpcType")]
    enum MenuRpcManager_RpcType: u8 {
        CancelCountdown = 30u8,
        CancelLevelStart = 19u8,
        CancelStartGameTime = 25u8,
        ClearRecommendedBeatmap = 8u8,
        ClearRecommendedGameplayModifiers = 13u8,
        ClearSelectedBeatmap = 38u8,
        ClearSelectedGameplayModifiers = 39u8,
        GetCountdownEndTime = 28u8,
        GetIsEntitledToLevel = 1u8,
        GetIsInLobby = 26u8,
        GetIsReady = 22u8,
        GetIsStartButtonEnabled = 36u8,
        GetMultiplayerGameState = 20u8,
        GetOwnedSongPacks = 31u8,
        GetPermissionConfiguration = 34u8,
        GetRecommendedBeatmap = 9u8,
        GetRecommendedGameplayModifiers = 14u8,
        GetSelectedBeatmap = 6u8,
        GetSelectedGameplayModifiers = 11u8,
        GetStartedLevel = 18u8,
        InvalidateLevelEntitlementStatuses = 3u8,
        InvalidatePlayerData = 40u8,
        LevelLoadError = 15u8,
        LevelLoadSuccess = 16u8,
        RecommendBeatmap = 7u8,
        RecommendGameplayModifiers = 12u8,
        RequestKickPlayer = 33u8,
        SelectLevelPack = 4u8,
        SetCountdownEndTime = 29u8,
        SetIsEntitledToLevel = 2u8,
        SetIsInLobby = 27u8,
        SetIsReady = 23u8,
        SetIsStartButtonEnabled = 37u8,
        SetMultiplayerGameState = 21u8,
        SetOwnedSongPacks = 32u8,
        SetPermissionConfiguration = 35u8,
        SetPlayersMissingEntitlementsToLevel = 0u8,
        SetSelectedBeatmap = 5u8,
        SetSelectedGameplayModifiers = 10u8,
        SetStartGameTime = 24u8,
        StartLevel = 17u8,
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SelectLevelPackRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SelectLevelPackRpc", feature = "MenuRpcManager+SelectLevelPackRpc")]
    class MenuRpcManager_SelectLevelPackRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetCountdownEndTimeRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetCountdownEndTimeRpc", feature = "MenuRpcManager+SetCountdownEndTimeRpc")]
    class MenuRpcManager_SetCountdownEndTimeRpc: crate::GlobalNamespace::RemoteProcedureCall_1<i64> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetIsEntitledToLevelRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetIsEntitledToLevelRpc", feature = "MenuRpcManager+SetIsEntitledToLevelRpc")]
    class MenuRpcManager_SetIsEntitledToLevelRpc: crate::GlobalNamespace::RemoteProcedureCall_2<__il::Gc<__il::Il2CppString>, i32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetIsInLobbyRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetIsInLobbyRpc", feature = "MenuRpcManager+SetIsInLobbyRpc")]
    class MenuRpcManager_SetIsInLobbyRpc: crate::GlobalNamespace::RemoteProcedureCall_1<bool> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetIsReadyRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetIsReadyRpc", feature = "MenuRpcManager+SetIsReadyRpc")]
    class MenuRpcManager_SetIsReadyRpc: crate::GlobalNamespace::RemoteProcedureCall_1<bool> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetIsStartButtonEnabledRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetIsStartButtonEnabledRpc", feature = "MenuRpcManager+SetIsStartButtonEnabledRpc")]
    class MenuRpcManager_SetIsStartButtonEnabledRpc: crate::GlobalNamespace::RemoteProcedureCall_1<crate::GlobalNamespace::CannotStartGameReason> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetMultiplayerGameStateRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetMultiplayerGameStateRpc", feature = "MenuRpcManager+SetMultiplayerGameStateRpc")]
    class MenuRpcManager_SetMultiplayerGameStateRpc: crate::GlobalNamespace::RemoteProcedureCall_1<crate::GlobalNamespace::MultiplayerGameState> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetOwnedSongPacksRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetOwnedSongPacksRpc", feature = "MenuRpcManager+SetOwnedSongPacksRpc")]
    class MenuRpcManager_SetOwnedSongPacksRpc: crate::GlobalNamespace::RemoteProcedureCall_1<crate::GlobalNamespace::SongPackMask> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetPlayersMissingEntitlementsToLevelRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetPlayersMissingEntitlementsToLevelRpc", feature = "MenuRpcManager+SetPlayersMissingEntitlementsToLevelRpc")]
    class MenuRpcManager_SetPlayersMissingEntitlementsToLevelRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetPlayersPermissionConfigurationRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetPlayersPermissionConfigurationRpc", feature = "MenuRpcManager+SetPlayersPermissionConfigurationRpc")]
    class MenuRpcManager_SetPlayersPermissionConfigurationRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetSelectedBeatmapRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetSelectedBeatmapRpc", feature = "MenuRpcManager+SetSelectedBeatmapRpc")]
    class MenuRpcManager_SetSelectedBeatmapRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetSelectedGameplayModifiersRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetSelectedGameplayModifiersRpc", feature = "MenuRpcManager+SetSelectedGameplayModifiersRpc")]
    class MenuRpcManager_SetSelectedGameplayModifiersRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+SetStartGameTimeRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/SetStartGameTimeRpc", feature = "MenuRpcManager+SetStartGameTimeRpc")]
    class MenuRpcManager_SetStartGameTimeRpc: crate::GlobalNamespace::RemoteProcedureCall_1<i64> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuRpcManager+StartLevelRpc")]
cordl_type! {
    #[il2cpp("", "MenuRpcManager/StartLevelRpc", feature = "MenuRpcManager+StartLevelRpc")]
    class MenuRpcManager_StartLevelRpc: crate::GlobalNamespace::RemoteProcedureCall_3<__il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, __il::Gc<crate::GlobalNamespace::GameplayModifiers>, i64> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
