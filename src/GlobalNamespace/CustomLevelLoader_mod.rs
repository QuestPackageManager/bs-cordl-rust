use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomLevelLoader")]
cordl_type! {
    #[il2cpp("", "CustomLevelLoader", feature = "CustomLevelLoader")]
    class CustomLevelLoader: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ICustomLevelLoader,
        }
        fields {
            pub _defaultEnvironmentInfo: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>,
            pub _defaultAllDirectionsEnvironmentInfo: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
