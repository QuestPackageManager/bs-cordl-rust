use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkConfigSO")]
cordl_type! {
    #[il2cpp("", "NetworkConfigSO", feature = "NetworkConfigSO")]
    class NetworkConfigSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INetworkConfig,
        }
        fields {
            pub _maxPartySize: i32,
            pub _discoveryPort: i32,
            pub _partyPort: i32,
            pub _multiplayerPort: i32,
            pub _masterServerPort: i32,
            pub _quickPlaySetupUrl: __il::Gc<__il::Il2CppString>,
            pub _graphUrl: __il::Gc<__il::Il2CppString>,
            pub _remoteAssetsHost: __il::Gc<__il::Il2CppString>,
            pub _graphAppId: u64,
            pub _useLocalServer: bool,
            pub _localServerPort: i32,
            pub _serviceEnvironment: crate::GlobalNamespace::ServiceEnvironment,
            pub _customLocation: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_customLocation() -> __il::Gc<__il::Il2CppString>;
            inst fn get_discoveryPort() -> i32;
            inst fn get_graphAccessToken() -> __il::Gc<__il::Il2CppString>;
            inst fn get_graphApiBaseUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn get_graphAppId() -> u64;
            inst fn get_graphQLUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isDevServer() -> bool;
            inst fn get_localServerPort() -> i32;
            inst fn get_masterServerPort() -> i32;
            inst fn get_maxPartySize() -> i32;
            inst fn get_multiplayerPort() -> i32;
            inst fn get_partyPort() -> i32;
            inst fn get_quickPlaySetupUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn get_remoteAssetsBaseUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn get_serviceEnvironment() -> crate::GlobalNamespace::ServiceEnvironment;
            inst fn get_useLocalServer() -> bool;
        }
    }
}
