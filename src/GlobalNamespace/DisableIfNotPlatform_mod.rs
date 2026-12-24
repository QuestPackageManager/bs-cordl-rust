use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisableIfNotPlatform")]
cordl_type! {
    #[il2cpp("", "DisableIfNotPlatform", feature = "DisableIfNotPlatform")]
    class DisableIfNotPlatform: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _whitelistPlatforms: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RuntimePlatform>>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
