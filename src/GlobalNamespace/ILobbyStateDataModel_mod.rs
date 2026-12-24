use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILobbyStateDataModel")]
cordl_type! {
    #[il2cpp("", "ILobbyStateDataModel", feature = "ILobbyStateDataModel")]
    interface ILobbyStateDataModel, contract = ILobbyStateDataModel_Methods {
        methods {
            virtual(9) fn Activate();
            virtual(10) fn Deactivate();
            virtual(11) fn GetPlayerById(userId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::IConnectedPlayer>;
            virtual(0) fn add_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            virtual(2) fn add_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            virtual(8) fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            virtual(6) fn get_connectedPlayers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>;
            virtual(4) fn get_isConnected() -> bool;
            virtual(5) fn get_localPlayer() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            virtual(7) fn get_rawConnectedPlayers() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>;
            virtual(1) fn remove_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            virtual(3) fn remove_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
        }
    }
}
