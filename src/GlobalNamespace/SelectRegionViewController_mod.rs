use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectRegionViewController")]
cordl_type! {
    #[il2cpp("", "SelectRegionViewController", feature = "SelectRegionViewController")]
    class SelectRegionViewController: crate::GlobalNamespace::CompletableViewController_1<crate::GlobalNamespace::Region>, marker = UnityObject {
        fields {
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _regionSelectionDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _regionLocalizationKeys: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::RegionToLocalizationKeyPair>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleRegionSelectionDropdownDidSelectCell(dropdown: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn _DidActivate_b__3_0() = "<DidActivate>b__3_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
