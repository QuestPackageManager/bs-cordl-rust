use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayer")]
cordl_type! {
    #[il2cpp("", "MockPlayer", feature = "MockPlayer")]
    class MockPlayer: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatSaberConnectedPlayer,
            crate::GlobalNamespace::IConnectedPlayer,
            crate::GlobalNamespace::INetworkPlayer,
        }
        fields {
            pub _isMe_k__BackingField: bool,
            pub _isConnected_k__BackingField: bool,
            pub _extension_k__BackingField: __il::Gc<crate::GlobalNamespace::ConnectedPlayerExtension>,
            pub avatarDidChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub _multiplayerAvatarsData: crate::GlobalNamespace::MultiplayerAvatarsData,
            pub _isAvatarResolved_k__BackingField: bool,
            pub _activeHand_k__BackingField: crate::GlobalNamespace::MultiplayerActiveHand,
            pub _isConnectionOwner_k__BackingField: bool,
            pub _isKicked_k__BackingField: bool,
            pub _currentPartySize_k__BackingField: i32,
            pub _selectionMask_k__BackingField: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub _configuration_k__BackingField: crate::GlobalNamespace::GameplayServerConfiguration,
            pub _isMyPartyOwner_k__BackingField: bool,
            pub _requiresPassword_k__BackingField: bool,
            pub _isWaitingOnJoin_k__BackingField: bool,
            pub _canInvite_k__BackingField: bool,
            pub _isWaitingOnInvite_k__BackingField: bool,
            pub _canKick_k__BackingField: bool,
            pub _canLeave_k__BackingField: bool,
            pub _canBlock_k__BackingField: bool,
            pub _canUnblock_k__BackingField: bool,
            pub _isReady: bool,
            pub _playerState: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _settings: __il::Gc<crate::GlobalNamespace::MockPlayerSettings>,
            pub _fsm: __il::Gc<crate::GlobalNamespace::MockPlayerFiniteStateMachine>,
            pub _gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
        }
        methods {
            inst fn Block();
            virtual(51) fn Connect(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>, nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateManager>, entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>);
            virtual(52) fn Disconnect();
            inst fn HasState(state: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Invite();
            virtual(54) fn Join_1() = "Join";
            virtual(53) fn Join_Il2CppString0(password: __il::Gc<__il::Il2CppString>) = "Join";
            inst fn Kick();
            inst fn Leave();
            ctor fn New(settings: __il::Gc<crate::GlobalNamespace::MockPlayerSettings>, isLocalPlayer: bool);
            inst fn RecommendBeatmapLevel(beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapLevelId: __il::Gc<__il::Il2CppString>);
            inst fn RecommendGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn ResendLevelEntitlement();
            inst fn SendInviteResponse(accept: bool);
            inst fn SendJoinResponse(accept: bool);
            inst fn SetMultiplayerAvatarsData(avatarsData: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn SetState(state: __il::Gc<__il::Il2CppString>, value: bool) -> bool;
            inst fn SimulateFail();
            inst fn SimulateGiveUp();
            inst fn SimulateReturnToMainMenu();
            inst fn Tick();
            inst fn Unblock();
            inst fn _ctor(settings: __il::Gc<crate::GlobalNamespace::MockPlayerSettings>, isLocalPlayer: bool) = ".ctor";
            inst fn add_avatarDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn get_activeHand() -> crate::GlobalNamespace::MultiplayerActiveHand;
            inst fn get_autoConnect() -> bool;
            inst fn get_canBlock() -> bool;
            inst fn get_canInvite() -> bool;
            virtual(50) fn get_canJoin() -> bool;
            inst fn get_canKick() -> bool;
            inst fn get_canLeave() -> bool;
            inst fn get_canUnblock() -> bool;
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn get_connectedPlayer() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            inst fn get_currentLatency() -> i64;
            inst fn get_currentPartySize() -> i32;
            inst fn get_disconnectedReason() -> crate::GlobalNamespace::DisconnectedReason;
            inst fn get_extension() -> __il::Gc<crate::GlobalNamespace::ConnectedPlayerExtension>;
            inst fn get_finishedLevel() -> bool;
            inst fn get_hasValidLatency() -> bool;
            inst fn get_inactiveByDefault() -> bool;
            inst fn get_isActive() -> bool;
            inst fn get_isAvatarResolved() -> bool;
            inst fn get_isConnected() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isDedicatedServer() -> bool;
            inst fn get_isKicked() -> bool;
            inst fn get_isMe() -> bool;
            inst fn get_isMyPartyOwner() -> bool;
            inst fn get_isPlayer() -> bool;
            inst fn get_isReady() -> bool;
            inst fn get_isTerminating() -> bool;
            inst fn get_isWaitingOnInvite() -> bool;
            inst fn get_isWaitingOnJoin() -> bool;
            inst fn get_multiplayerAvatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
            inst fn get_offsetSyncTime() -> i64;
            inst fn get_requiresPassword() -> bool;
            inst fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            inst fn get_sortIndex() -> i32;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_wantsToPlayNextLevel() -> bool;
            inst fn get_wasActiveAtLevelStart() -> bool;
            inst fn remove_avatarDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn set_activeHand(value: crate::GlobalNamespace::MultiplayerActiveHand);
            inst fn set_canBlock(value: bool);
            inst fn set_canInvite(value: bool);
            inst fn set_canKick(value: bool);
            inst fn set_canLeave(value: bool);
            inst fn set_canUnblock(value: bool);
            inst fn set_configuration(value: crate::GlobalNamespace::GameplayServerConfiguration);
            inst fn set_currentPartySize(value: i32);
            inst fn set_finishedLevel(value: bool);
            inst fn set_isActive(value: bool);
            inst fn set_isAvatarResolved(value: bool);
            inst fn set_isConnected(value: bool);
            inst fn set_isConnectionOwner(value: bool);
            inst fn set_isDedicatedServer(value: bool);
            inst fn set_isKicked(value: bool);
            inst fn set_isMyPartyOwner(value: bool);
            inst fn set_isPlayer(value: bool);
            inst fn set_isReady(value: bool);
            inst fn set_isTerminating(value: bool);
            inst fn set_isWaitingOnInvite(value: bool);
            inst fn set_isWaitingOnJoin(value: bool);
            inst fn set_multiplayerAvatarsData(value: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn set_requiresPassword(value: bool);
            inst fn set_selectionMask(value: crate::GlobalNamespace::BeatmapLevelSelectionMask);
            inst fn set_wantsToPlayNextLevel(value: bool);
            inst fn set_wasActiveAtLevelStart(value: bool);
        }
    }
}
