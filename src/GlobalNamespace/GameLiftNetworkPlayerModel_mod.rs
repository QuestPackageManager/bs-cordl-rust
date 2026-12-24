use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameLiftNetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "GameLiftNetworkPlayerModel", feature = "GameLiftNetworkPlayerModel")]
    class GameLiftNetworkPlayerModel: crate::GlobalNamespace::NetworkPlayerModel_1<__il::Gc<crate::GlobalNamespace::GameLiftConnectionManager>>, marker = UnityObject {
        fields {
            pub _gameLiftPlayerSessionProvider: __il::Gc<crate::BGNet::Core::GameLift::IGameLiftPlayerSessionProvider>,
            pub _cachedConnectToServerParams: __il::Gc<crate::GlobalNamespace::GameLiftConnectionManager_ConnectToServerParams>,
            pub _cachedStartClientParams: __il::Gc<crate::GlobalNamespace::GameLiftConnectionManager_StartClientParams>,
        }
        methods {
            virtual(67) fn GetConnectToServerParams(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration, secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<__il::Gc<crate::GlobalNamespace::GameLiftConnectionManager>>>;
            virtual(68) fn GetStartClientParams(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration) -> __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<__il::Gc<crate::GlobalNamespace::GameLiftConnectionManager>>>;
            ctor fn New();
            virtual(69) fn RefreshPublicServers(localSelectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, localConfiguration: crate::GlobalNamespace::GameplayServerConfiguration, onSuccess: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::PublicServerInfo>>>>, onFailure: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::ConnectionFailedReason>>);
            virtual(9) fn Update();
            inst fn _ctor() = ".ctor";
            virtual(65) fn get_code() -> __il::Gc<__il::Il2CppString>;
            virtual(40) fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            virtual(66) fn get_partyOwnerId() -> __il::Gc<__il::Il2CppString>;
            virtual(64) fn get_secret() -> __il::Gc<__il::Il2CppString>;
            virtual(41) fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
        }
    }
}
