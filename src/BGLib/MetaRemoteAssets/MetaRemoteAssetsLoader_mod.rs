use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+MetaRemoteAssetsLoader")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets", "MetaRemoteAssetsLoader", feature = "BGLib+MetaRemoteAssets+MetaRemoteAssetsLoader")]
    class MetaRemoteAssetsLoader: crate::BGLib::AppFlow::Initialization::AsyncLoader, marker = UnityObject {
        fields {
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::NetworkConfigSO>,
            pub _metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>,
        }
        methods {
            inst fn ApplyAddressablesOverrides();
            virtual(5) fn LoadInternalAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn WebRequestOverride(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_synchronizationStep() -> crate::BGLib::AppFlow::Initialization::AsyncLoader_SynchronizationStep;
        }
    }
}
