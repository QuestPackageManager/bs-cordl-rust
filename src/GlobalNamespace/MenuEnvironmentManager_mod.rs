use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuEnvironmentManager")]
cordl_type! {
    #[il2cpp("", "MenuEnvironmentManager", feature = "MenuEnvironmentManager")]
    class MenuEnvironmentManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _data: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MenuEnvironmentManager_MenuEnvironmentObjects>>>,
            pub _prevMenuEnvironmentType: crate::GlobalNamespace::MenuEnvironmentManager_MenuEnvironmentType,
        }
        types {
            #[cfg(feature = "MenuEnvironmentManager+MenuEnvironmentObjects")]
            pub MenuEnvironmentObjects = crate::GlobalNamespace::MenuEnvironmentManager_MenuEnvironmentObjects;
            #[cfg(feature = "MenuEnvironmentManager+MenuEnvironmentType")]
            pub MenuEnvironmentType = crate::GlobalNamespace::MenuEnvironmentManager_MenuEnvironmentType;
        }
        methods {
            ctor fn New();
            inst fn ShowEnvironmentType(menuEnvironmentType: crate::GlobalNamespace::MenuEnvironmentManager_MenuEnvironmentType);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MenuEnvironmentManager+MenuEnvironmentObjects")]
cordl_type! {
    #[il2cpp("", "MenuEnvironmentManager/MenuEnvironmentObjects", feature = "MenuEnvironmentManager+MenuEnvironmentObjects")]
    class MenuEnvironmentManager_MenuEnvironmentObjects: __il::Il2CppObject {
        fields {
            pub _menuEnvironmentType: crate::GlobalNamespace::MenuEnvironmentManager_MenuEnvironmentType,
            pub _wrapper: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_menuEnvironmentType() -> crate::GlobalNamespace::MenuEnvironmentManager_MenuEnvironmentType;
            inst fn get_wrapper() -> __il::Gc<crate::UnityEngine::GameObject>;
        }
    }
}
#[cfg(feature = "cordl_class_MenuEnvironmentManager+MenuEnvironmentType")]
cordl_type! {
    #[il2cpp("", "MenuEnvironmentManager/MenuEnvironmentType")]
    enum MenuEnvironmentManager_MenuEnvironmentType: i32 {
        Default = 1i32,
        Lobby = 2i32,
        None = 0i32,
    }
}
