use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPAPluginsDirDeleter")]
cordl_type! {
    #[il2cpp("", "IPAPluginsDirDeleter", feature = "IPAPluginsDirDeleter")]
    class IPAPluginsDirDeleter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
