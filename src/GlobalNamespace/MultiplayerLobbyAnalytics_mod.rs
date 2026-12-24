use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyAnalytics")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyAnalytics", feature = "MultiplayerLobbyAnalytics")]
    class MultiplayerLobbyAnalytics: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _gameServerLobbyFlowCoordinator: __il::Gc<crate::GlobalNamespace::GameServerLobbyFlowCoordinatorBase>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
        }
        methods {
            inst fn Awake();
            inst fn GetEventTypeFromLobbyType(lobbyType: crate::GlobalNamespace::GameServerLobbyFlowCoordinatorBase_LobbyType) -> __il::Gc<__il::Il2CppString>;
            inst fn HandleGameServerLobbyFlowCoordinatorDidFinish();
            inst fn HandleGameServerLobbyFlowCoordinatorDidOpenInvitePanel();
            inst fn HandleGameServerLobbyFlowCoordinatorDidSetupEvent();
            inst fn HandleGameServerLobbyFlowCoordinatorStartGameOrReady();
            inst fn LogClick(clickData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
