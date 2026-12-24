use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerSessionManager_1")]
cordl_type! {
    #[il2cpp("", "IMultiplayerSessionManager`1", feature = "IMultiplayerSessionManager_1")]
    interface IMultiplayerSessionManager_1<TConnectedPlayer>, contract = IMultiplayerSessionManager_1_Methods {
        types {
            #[cfg(feature = "IMultiplayerSessionManager_1+IMultiplayerSessionInitializer")]
            IMultiplayerSessionInitializer = crate::GlobalNamespace::IMultiplayerSessionManager_1_IMultiplayerSessionInitializer<TConnectedPlayer>;
        }
        methods {
            virtual(34) fn Disconnect();
            virtual(30) fn EndSession();
            virtual(32) fn GetConnectedPlayer(index: i32) -> TConnectedPlayer;
            virtual(31) fn GetPlayerByUserId(userId: __il::Gc<__il::Il2CppString>) -> TConnectedPlayer;
            virtual(33) fn KickPlayer(userId: __il::Gc<__il::Il2CppString>);
            virtual(42) fn LocalPlayerHasState(state: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(35) fn Send<T>(message: T);
            virtual(36) fn SendToPlayer<T>(message: T, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            virtual(37) fn SendUnreliable<T>(message: T);
            virtual(38) fn SendUnreliableEncryptedToPlayer<T>(message: T, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            virtual(40) fn SendUnreliableFromPlayerToPlayer<T>(message: T, fromPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>, toPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            virtual(39) fn SendUnreliableOnlyToFirstDegreeConnections<T>(message: T);
            virtual(41) fn SetLocalPlayerState(state: __il::Gc<__il::Il2CppString>, hasState: bool);
            virtual(29) fn SetMaxPlayerCount(maxPlayerCount: i32);
            virtual(13) fn add_connectedEvent(value: __il::Gc<crate::System::Action>);
            virtual(15) fn add_connectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            virtual(23) fn add_connectionOwnerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            virtual(25) fn add_disconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            virtual(17) fn add_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            virtual(19) fn add_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            virtual(21) fn add_playerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            virtual(27) fn add_pollUpdateEvent(value: __il::Gc<crate::System::Action>);
            virtual(5) fn get_connectedPlayerCount() -> i32;
            virtual(11) fn get_connectedPlayers() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<TConnectedPlayer>>;
            virtual(12) fn get_connectionOwner() -> TConnectedPlayer;
            virtual(7) fn get_isConnected() -> bool;
            virtual(8) fn get_isConnecting() -> bool;
            virtual(6) fn get_isConnectingOrConnected() -> bool;
            virtual(1) fn get_isConnectionOwner() -> bool;
            virtual(9) fn get_isDisconnecting() -> bool;
            virtual(10) fn get_isSpectating() -> bool;
            virtual(3) fn get_isSyncTimeInitialized() -> bool;
            virtual(0) fn get_localPlayer() -> TConnectedPlayer;
            virtual(4) fn get_maxPlayerCount() -> i32;
            virtual(2) fn get_syncTime() -> i64;
            virtual(14) fn remove_connectedEvent(value: __il::Gc<crate::System::Action>);
            virtual(16) fn remove_connectionFailedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            virtual(24) fn remove_connectionOwnerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            virtual(26) fn remove_disconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            virtual(18) fn remove_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            virtual(20) fn remove_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            virtual(22) fn remove_playerStateChangedEvent(value: __il::Gc<crate::System::Action_1<TConnectedPlayer>>);
            virtual(28) fn remove_pollUpdateEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_IMultiplayerSessionManager_1+IMultiplayerSessionInitializer")]
cordl_type! {
    #[il2cpp("", "IMultiplayerSessionManager`1/IMultiplayerSessionInitializer", feature = "IMultiplayerSessionManager_1+IMultiplayerSessionInitializer")]
    interface IMultiplayerSessionManager_1_IMultiplayerSessionInitializer<TConnectedPlayer>, contract = IMultiplayerSessionManager_1_IMultiplayerSessionInitializer_Methods {
        methods {
            virtual(0) fn InitializeLocalPlayerSessionState();
        }
    }
}
