use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentBrandingManager")]
cordl_type! {
    #[il2cpp("", "EnvironmentBrandingManager", feature = "EnvironmentBrandingManager")]
    class EnvironmentBrandingManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _brandingObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _replacementBrandingObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _initData: __il::Gc<crate::GlobalNamespace::EnvironmentBrandingManager_InitData>,
        }
        types {
            #[cfg(feature = "EnvironmentBrandingManager+InitData")]
            pub InitData = crate::GlobalNamespace::EnvironmentBrandingManager_InitData;
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_EnvironmentBrandingManager+InitData")]
cordl_type! {
    #[il2cpp("", "EnvironmentBrandingManager/InitData", feature = "EnvironmentBrandingManager+InitData")]
    class EnvironmentBrandingManager_InitData: __il::Il2CppObject {
        fields {
            pub hideBranding: bool,
        }
        methods {
            ctor fn New(hideBranding: bool);
            inst fn _ctor(hideBranding: bool) = ".ctor";
        }
    }
}
