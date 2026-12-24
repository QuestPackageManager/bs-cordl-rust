use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainSettingsMenuViewController")]
cordl_type! {
    #[il2cpp("", "MainSettingsMenuViewController", feature = "MainSettingsMenuViewController")]
    class MainSettingsMenuViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub didSelectSettingsSubMenuEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SettingsSubMenuInfo>, i32>>,
            pub _settingsSubMenuInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SettingsSubMenuInfo>>>,
            pub _settingsMenuSegmentedControl: __il::Gc<crate::HMUI::TextSegmentedControl>,
            pub _selectedSubMenuInfo: __il::Gc<crate::GlobalNamespace::SettingsSubMenuInfo>,
            pub _selectedSubMenuInfoIdx: i32,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleSettingsMenuSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellIdx: i32);
            inst fn Init(selectedSubMenuInfoIdx: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectSettingsSubMenuEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SettingsSubMenuInfo>, i32>>);
            inst fn get_numberOfSubMenus() -> i32;
            inst fn get_selectedSubMenuInfo() -> __il::Gc<crate::GlobalNamespace::SettingsSubMenuInfo>;
            inst fn remove_didSelectSettingsSubMenuEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SettingsSubMenuInfo>, i32>>);
        }
    }
}
