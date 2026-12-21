use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+Initialization+ResourceManagerRuntimeData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Initialization", "ResourceManagerRuntimeData", feature = "UnityEngine+AddressableAssets+Initialization+ResourceManagerRuntimeData")]
    class ResourceManagerRuntimeData: __il::Il2CppObject {
        fields {
            pub m_buildTarget: __il::Gc<__il::Il2CppString>,
            pub m_SettingsHash: __il::Gc<__il::Il2CppString>,
            pub m_CatalogLocations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationData>>>,
            pub m_LogResourceManagerExceptions: bool,
            pub m_ExtraInitializationData: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData>>,
            pub m_DisableCatalogUpdateOnStart: bool,
            pub m_IsLocalCatalogInBundle: bool,
            pub m_CertificateHandlerType: crate::UnityEngine::ResourceManagement::Util::SerializedType,
            pub m_AddressablesVersion: __il::Gc<__il::Il2CppString>,
            pub m_maxConcurrentWebRequests: i32,
            pub m_CatalogRequestsTimeout: i32,
        }
        consts {
            kCatalogAddress: &'static str = "AddressablesMainContentCatalog";
            kTypeTreeDataAddress: &'static str = "AddressablesTypeTreeData";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AddressablesVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_BuildTarget() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CatalogLocations() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocators::ResourceLocationData>>>;
            inst fn get_CatalogRequestsTimeout() -> i32;
            inst fn get_CertificateHandlerType() -> __il::Gc<crate::System::Type>;
            inst fn get_DisableCatalogUpdateOnStartup() -> bool;
            inst fn get_InitializationObjects() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData>>;
            inst fn get_IsLocalCatalogInBundle() -> bool;
            inst fn get_LogResourceManagerExceptions() -> bool;
            inst fn get_MaxConcurrentWebRequests() -> i32;
            inst fn get_SettingsHash() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AddressablesVersion(value: __il::Gc<__il::Il2CppString>);
            inst fn set_BuildTarget(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CatalogRequestsTimeout(value: i32);
            inst fn set_CertificateHandlerType(value: __il::Gc<crate::System::Type>);
            inst fn set_DisableCatalogUpdateOnStartup(value: bool);
            inst fn set_IsLocalCatalogInBundle(value: bool);
            inst fn set_LogResourceManagerExceptions(value: bool);
            inst fn set_MaxConcurrentWebRequests(value: i32);
            inst fn set_SettingsHash(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
