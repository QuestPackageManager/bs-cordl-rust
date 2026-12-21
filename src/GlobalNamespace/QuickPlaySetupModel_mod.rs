use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuickPlaySetupModel")]
cordl_type! {
    #[il2cpp("", "QuickPlaySetupModel", feature = "QuickPlaySetupModel")]
    class QuickPlaySetupModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IQuickPlaySetupModel,
        }
        fields {
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>,
            pub _client: __il::Gc<crate::System::Net::Http::HttpClient>,
            pub _request: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData>>>,
            pub _lastRequestTime: crate::System::DateTime,
        }
        consts {
            kRequestCacheTimeoutMinutes: i32 = 5i32;
            kRequestTimeoutSeconds: i32 = 60i32;
        }
        types {
            #[cfg(feature = "QuickPlaySetupModel+QuickPlaySetupDataFB")]
            pub QuickPlaySetupDataFB = crate::GlobalNamespace::QuickPlaySetupModel_QuickPlaySetupDataFB;
        }
        methods {
            inst fn GetQuickPlaySetupAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData>>>;
            inst fn GetQuickPlaySetupInternal() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData>>>;
            inst fn Init();
            inst fn IsQuickPlaySetupTaskValid() -> bool;
            inst fn IsUrlValid(url: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn StartRequest();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_QuickPlaySetupModel+QuickPlaySetupDataFB")]
cordl_type! {
    #[il2cpp("", "QuickPlaySetupModel/QuickPlaySetupDataFB", feature = "QuickPlaySetupModel+QuickPlaySetupDataFB")]
    class QuickPlaySetupModel_QuickPlaySetupDataFB: __il::Il2CppObject {
        fields {
            pub data: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
