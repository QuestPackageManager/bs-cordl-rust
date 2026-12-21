use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+Installers+MetaRemoteAssetsInstaller")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets.Installers", "MetaRemoteAssetsInstaller", feature = "BGLib+MetaRemoteAssets+Installers+MetaRemoteAssetsInstaller")]
    class MetaRemoteAssetsInstaller: crate::Zenject::Installer_1<__il::Gc<crate::BGLib::MetaRemoteAssets::Installers::MetaRemoteAssetsInstaller>> {
        fields {
            pub _useMock: bool,
        }
        methods {
            static fn GetPlatform() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn InstallBindings();
            inst fn InstallRemoteCatalogLoader();
            ctor fn New(useMock: bool);
            inst fn _ctor(useMock: bool) = ".ctor";
        }
    }
}
