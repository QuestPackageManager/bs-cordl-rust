use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BaseViewControllersInstaller")]
cordl_type! {
    #[il2cpp("", "BaseViewControllersInstaller", feature = "BaseViewControllersInstaller")]
    class BaseViewControllersInstaller: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        fields {
            pub _simpleDialogPromptViewControllerPrefab: __il::Gc<crate::GlobalNamespace::SimpleDialogPromptViewController>,
            pub _safeAreaFocusedSimpleDialogPromptViewControllerPrefab: __il::Gc<crate::GlobalNamespace::SafeAreaFocusedSimpleDialogPromptViewController>,
        }
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
