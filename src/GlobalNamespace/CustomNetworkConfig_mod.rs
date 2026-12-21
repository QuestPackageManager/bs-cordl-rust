use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomNetworkConfig")]
cordl_type! {
    #[il2cpp("", "CustomNetworkConfig", feature = "CustomNetworkConfig")]
    class CustomNetworkConfig: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::INetworkConfig,
        }
        fields {
            pub _maxPartySize_k__BackingField: i32,
            pub _discoveryPort_k__BackingField: i32,
            pub _partyPort_k__BackingField: i32,
            pub _multiplayerPort_k__BackingField: i32,
            pub _masterServerPort_k__BackingField: i32,
            pub _graphApiBaseUrl_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _remoteAssetsBaseUrl_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _isDevServer_k__BackingField: bool,
            pub _graphAccessToken_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _graphAppId_k__BackingField: u64,
            pub _serviceEnvironment_k__BackingField: crate::GlobalNamespace::ServiceEnvironment,
            pub _customLocation_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _useLocalServer_k__BackingField: bool,
            pub _localServerPort_k__BackingField: i32,
        }
        methods {
            ctor fn New(fromNetworkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>, customServerHostName: __il::Gc<__il::Il2CppString>, port: i32);
            inst fn _ctor(fromNetworkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>, customServerHostName: __il::Gc<__il::Il2CppString>, port: i32) = ".ctor";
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
