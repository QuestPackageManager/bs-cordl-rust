use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyPlayersDataModel")]
cordl_type! {
    #[il2cpp("", "LobbyPlayersDataModel", feature = "LobbyPlayersDataModel")]
    class LobbyPlayersDataModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILobbyPlayersDataModel,
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>>,
            crate::System::Collections::Generic::IReadOnlyDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub _menuRpcManager: __il::Gc<crate::GlobalNamespace::IMenuRpcManager>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _lobbyPlayerPermissionsModel: __il::Gc<crate::GlobalNamespace::LobbyPlayerPermissionsModel>,
            pub _emptyLobbyPlayerData: __il::Gc<crate::GlobalNamespace::LobbyPlayerData>,
            pub _playersData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::LobbyPlayerData>>>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _partyOwnerId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub didChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn Activate();
            inst fn ClearData();
            inst fn ClearLocalPlayerBeatmapLevel();
            inst fn ClearLocalPlayerGameplayModifiers();
            inst fn ClearRecommendations();
            inst fn ContainsKey(key: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Deactivate();
            inst fn Dispose();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>>>;
            inst fn GetOrCreateLobbyPlayerDataModel(userId: __il::Gc<__il::Il2CppString>, alreadyExists: __il::ByRefMut<bool>) -> __il::Gc<crate::GlobalNamespace::LobbyPlayerData>;
            inst fn HandleMenuRpcManagerClearBeatmap(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerClearRecommendedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerGetIsInLobby(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerGetIsReady(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerGetOwnedSongPacks(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerGetRecommendedBeatmap(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerGetRecommendedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerRecommendBeatmap(userId: __il::Gc<__il::Il2CppString>, beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>);
            inst fn HandleMenuRpcManagerRecommendGameplayModifiers(userId: __il::Gc<__il::Il2CppString>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn HandleMenuRpcManagerSetIsInLobby(userId: __il::Gc<__il::Il2CppString>, isInLobby: bool);
            inst fn HandleMenuRpcManagerSetIsReady(userId: __il::Gc<__il::Il2CppString>, isReady: bool);
            inst fn HandleMenuRpcManagerSetPlayersPermissionConfiguration(userId: __il::Gc<__il::Il2CppString>, playersLobbyPermissionConfiguration: __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>);
            inst fn HandleMultiplayerSessionManagerPlayerConnected(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleMultiplayerSessionManagerPlayerDisconnected(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleMultiplayerSessionManagerPlayerStateChanged(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn ILobbyPlayersDataModel_SetLocalPlayerBeatmapLevel(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) = "ILobbyPlayersDataModel.SetLocalPlayerBeatmapLevel";
            ctor fn New();
            inst fn NotifyModelChange(userId: __il::Gc<__il::Il2CppString>);
            inst fn RequestKickPlayer(userId: __il::Gc<__il::Il2CppString>);
            inst fn SetLocalPlayerBeatmapLevel(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn SetLocalPlayerGameplayModifiers(modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn SetLocalPlayerIsActive__cordl_bool0(isActive: bool) = "SetLocalPlayerIsActive";
            inst fn SetLocalPlayerIsActive__cordl_bool1(isActive: bool, notifyChange: bool) = "SetLocalPlayerIsActive";
            inst fn SetLocalPlayerIsInLobby__cordl_bool0(isInLobby: bool) = "SetLocalPlayerIsInLobby";
            inst fn SetLocalPlayerIsInLobby__cordl_bool1(isInLobby: bool, notifyChange: bool) = "SetLocalPlayerIsInLobby";
            inst fn SetLocalPlayerIsReady__cordl_bool0(isReady: bool) = "SetLocalPlayerIsReady";
            inst fn SetLocalPlayerIsReady__cordl_bool1(isReady: bool, notifyChange: bool) = "SetLocalPlayerIsReady";
            inst fn SetOwnedSongPacks();
            inst fn SetPlayerBeatmapLevel(userId: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn SetPlayerGameplayModifiers(userId: __il::Gc<__il::Il2CppString>, modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn SetPlayerIsActive(userId: __il::Gc<__il::Il2CppString>, isActive: bool, notifyChange: bool);
            inst fn SetPlayerIsInLobby(userId: __il::Gc<__il::Il2CppString>, isInLobby: bool, notifyChange: bool);
            inst fn SetPlayerIsPartyOwner(userId: __il::Gc<__il::Il2CppString>, isPartyOwner: bool, notifyChange: bool);
            inst fn SetPlayerIsReady(userId: __il::Gc<__il::Il2CppString>, isReady: bool, notifyChange: bool);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetValue(key: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn get_Count() -> i32;
            inst fn get_Item(userId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>>;
            inst fn get_localUserId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_partyOwnerId() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_didChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_partyOwnerId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
