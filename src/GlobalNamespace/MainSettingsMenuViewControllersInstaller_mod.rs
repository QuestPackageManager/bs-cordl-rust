use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainSettingsMenuViewControllersInstaller")]
cordl_type! {
    #[il2cpp("", "MainSettingsMenuViewControllersInstaller", feature = "MainSettingsMenuViewControllersInstaller")]
    class MainSettingsMenuViewControllersInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _defaultSettingsMenuViewController: __il::Gc<crate::GlobalNamespace::MainSettingsMenuViewController>,
            pub _oculusPCSettingsMenuViewController: __il::Gc<crate::GlobalNamespace::MainSettingsMenuViewController>,
            pub _questSettingsMenuViewController: __il::Gc<crate::GlobalNamespace::MainSettingsMenuViewController>,
            pub _psvrSettingsMenuViewController: __il::Gc<crate::GlobalNamespace::MainSettingsMenuViewController>,
            pub _psvr2SettingsMenuViewController: __il::Gc<crate::GlobalNamespace::MainSettingsMenuViewController>,
            pub _tabBarViewControllerPrefab: __il::Gc<crate::GlobalNamespace::TabBarViewController>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
