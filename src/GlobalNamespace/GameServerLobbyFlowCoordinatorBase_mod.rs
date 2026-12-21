use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerLobbyFlowCoordinatorBase")]
cordl_type! {
    #[il2cpp("", "GameServerLobbyFlowCoordinatorBase", feature = "GameServerLobbyFlowCoordinatorBase")]
    class GameServerLobbyFlowCoordinatorBase: crate::HMUI::FlowCoordinator {
        types {
            #[cfg(feature = "GameServerLobbyFlowCoordinatorBase+LobbyType")]
            pub LobbyType = crate::GlobalNamespace::GameServerLobbyFlowCoordinatorBase_LobbyType;
        }
        methods {
            virtual(21) fn GetLobbyType() -> crate::GlobalNamespace::GameServerLobbyFlowCoordinatorBase_LobbyType;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(13) fn add_didFinishEvent(value: __il::Gc<crate::System::Action>);
            virtual(19) fn add_didOpenInvitePanelEvent(value: __il::Gc<crate::System::Action>);
            virtual(17) fn add_didSetupEvent(value: __il::Gc<crate::System::Action>);
            virtual(15) fn add_startGameOrReadyEvent(value: __il::Gc<crate::System::Action>);
            virtual(11) fn add_willFinishEvent(value: __il::Gc<crate::System::Action>);
            virtual(14) fn remove_didFinishEvent(value: __il::Gc<crate::System::Action>);
            virtual(20) fn remove_didOpenInvitePanelEvent(value: __il::Gc<crate::System::Action>);
            virtual(18) fn remove_didSetupEvent(value: __il::Gc<crate::System::Action>);
            virtual(16) fn remove_startGameOrReadyEvent(value: __il::Gc<crate::System::Action>);
            virtual(12) fn remove_willFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_GameServerLobbyFlowCoordinatorBase+LobbyType")]
cordl_type! {
    #[il2cpp("", "GameServerLobbyFlowCoordinatorBase/LobbyType")]
    enum GameServerLobbyFlowCoordinatorBase_LobbyType: i32 {
        ClientSetup = 1i32,
        HostSetup = 0i32,
        Party = 3i32,
        QuickPlayLobby = 2i32,
    }
}
