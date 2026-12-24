use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainMenuAdditionalComponentsInstaller")]
cordl_type! {
    #[il2cpp("", "MainMenuAdditionalComponentsInstaller", feature = "MainMenuAdditionalComponentsInstaller")]
    class MainMenuAdditionalComponentsInstaller: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
