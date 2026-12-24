use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INetworkConfig")]
cordl_type! {
    #[il2cpp("", "INetworkConfig", feature = "INetworkConfig")]
    interface INetworkConfig, contract = INetworkConfig_Methods {
        methods {
            virtual(15) fn get_customLocation() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_discoveryPort() -> i32;
            virtual(10) fn get_graphAccessToken() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_graphApiBaseUrl() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_graphAppId() -> u64;
            virtual(7) fn get_graphQLUrl() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_isDevServer() -> bool;
            virtual(12) fn get_localServerPort() -> i32;
            virtual(4) fn get_masterServerPort() -> i32;
            virtual(0) fn get_maxPartySize() -> i32;
            virtual(3) fn get_multiplayerPort() -> i32;
            virtual(2) fn get_partyPort() -> i32;
            virtual(5) fn get_quickPlaySetupUrl() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_remoteAssetsBaseUrl() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_serviceEnvironment() -> crate::GlobalNamespace::ServiceEnvironment;
            virtual(13) fn get_useLocalServer() -> bool;
        }
    }
}
