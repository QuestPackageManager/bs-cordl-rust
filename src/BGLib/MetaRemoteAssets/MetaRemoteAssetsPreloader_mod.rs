use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+MetaRemoteAssetsPreloader")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets", "MetaRemoteAssetsPreloader", feature = "BGLib+MetaRemoteAssets+MetaRemoteAssetsPreloader")]
    class MetaRemoteAssetsPreloader: crate::BGLib::AppFlow::Initialization::AsyncPreloader {
        fields {
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::NetworkConfigSO>,
        }
        methods {
            inst fn ApplyAddressablesOverrides();
            ctor fn New();
            virtual(9) fn PreloadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WebRequestOverride(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>);
            inst fn _ctor() = ".ctor";
        }
    }
}
