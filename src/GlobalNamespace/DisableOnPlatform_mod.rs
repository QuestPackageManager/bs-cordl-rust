use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisableOnPlatform")]
cordl_type! {
    #[il2cpp("", "DisableOnPlatform", feature = "DisableOnPlatform")]
    class DisableOnPlatform: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _disabledPlatforms: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RuntimePlatform>>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
