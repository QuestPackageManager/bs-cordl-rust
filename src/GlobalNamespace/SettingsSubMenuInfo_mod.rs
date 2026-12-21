use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SettingsSubMenuInfo")]
cordl_type! {
    #[il2cpp("", "SettingsSubMenuInfo", feature = "SettingsSubMenuInfo")]
    class SettingsSubMenuInfo: __il::Il2CppObject {
        fields {
            pub _viewController: __il::Gc<crate::HMUI::ViewController>,
            pub _menuName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_localizedMenuName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_viewController() -> __il::Gc<crate::HMUI::ViewController>;
        }
    }
}
