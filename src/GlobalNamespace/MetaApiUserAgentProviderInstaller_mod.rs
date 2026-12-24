use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MetaApiUserAgentProviderInstaller")]
cordl_type! {
    #[il2cpp("", "MetaApiUserAgentProviderInstaller", feature = "MetaApiUserAgentProviderInstaller")]
    class MetaApiUserAgentProviderInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
