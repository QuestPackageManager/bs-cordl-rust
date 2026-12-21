use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+Installers+MetaRemoteAssetsInstaller")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets.Installers", "MetaRemoteAssetsInstaller", feature = "BGLib+MetaRemoteAssets+Installers+MetaRemoteAssetsInstaller")]
    class MetaRemoteAssetsInstaller: crate::Zenject::ScriptableObjectInstaller {
        fields {
            pub _appInitSetupData: __il::Gc<crate::GlobalNamespace::AppInitSetupData>,
        }
        methods {
            static fn GetPlatform() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn InstallBindings();
            inst fn InstallRemoteCatalogLoader();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
