use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerStatusModel")]
cordl_type! {
    #[il2cpp("", "MultiplayerStatusModel", feature = "MultiplayerStatusModel")]
    class MultiplayerStatusModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMultiplayerStatusModel,
        }
        fields {
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>,
            pub _metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>,
            pub _client: __il::Gc<crate::System::Net::Http::HttpClient>,
            pub _request: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::MultiplayerStatusData>>>,
        }
        consts {
            kMultiplayerStatusPath: &'static str = "beat_saber_multiplayer_status";
            kRequestTimeoutSeconds: i32 = 60i32;
        }
        types {
            #[cfg(feature = "MultiplayerStatusModel+MultiplayerStatusDataFB")]
            pub MultiplayerStatusDataFB = crate::GlobalNamespace::MultiplayerStatusModel_MultiplayerStatusDataFB;
        }
        methods {
            inst fn GetMultiplayerStatusAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::MultiplayerStatusData>>>;
            inst fn GetMultiplayerStatusAsyncInternal() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::MultiplayerStatusData>>>;
            inst fn Init();
            inst fn IsAvailabilityTaskValid() -> bool;
            ctor fn New();
            inst fn StartRequest();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerStatusModel+MultiplayerStatusDataFB")]
cordl_type! {
    #[il2cpp("", "MultiplayerStatusModel/MultiplayerStatusDataFB", feature = "MultiplayerStatusModel+MultiplayerStatusDataFB")]
    class MultiplayerStatusModel_MultiplayerStatusDataFB: __il::Il2CppObject {
        fields {
            pub data: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MultiplayerStatusData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
