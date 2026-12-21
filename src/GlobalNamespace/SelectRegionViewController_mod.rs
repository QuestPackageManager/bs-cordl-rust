use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectRegionViewController")]
cordl_type! {
    #[il2cpp("", "SelectRegionViewController", feature = "SelectRegionViewController")]
    class SelectRegionViewController: crate::GlobalNamespace::CompletableViewController_1<crate::GlobalNamespace::SelectRegionViewController_Region> {
        fields {
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _regionSelectionDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _regionLocalizationKeys: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::SelectRegionViewController_RegionToLocalizationKeyPair>>,
        }
        types {
            #[cfg(feature = "SelectRegionViewController+Region")]
            pub Region = crate::GlobalNamespace::SelectRegionViewController_Region;
            #[cfg(feature = "SelectRegionViewController+RegionToLocalizationKeyPair")]
            pub RegionToLocalizationKeyPair = crate::GlobalNamespace::SelectRegionViewController_RegionToLocalizationKeyPair;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleRegionSelectionDropdownDidSelectCell(dropdown: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn _DidActivate_b__5_0() = "<DidActivate>b__5_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SelectRegionViewController+Region")]
cordl_type! {
    #[il2cpp("", "SelectRegionViewController/Region")]
    enum SelectRegionViewController_Region: i32 {
        Europe = 2i32,
        Japan = 4i32,
        None = 0i32,
        NorthAndSouthAmerica = 1i32,
        Other = 5i32,
        SouthKorea = 3i32,
    }
}
#[cfg(feature = "cordl_class_SelectRegionViewController+RegionToLocalizationKeyPair")]
cordl_type! {
    #[il2cpp("", "SelectRegionViewController/RegionToLocalizationKeyPair", feature = "SelectRegionViewController+RegionToLocalizationKeyPair")]
    struct SelectRegionViewController_RegionToLocalizationKeyPair {
        fields {
            pub region: crate::GlobalNamespace::SelectRegionViewController_Region,
            pub localizationKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(region: crate::GlobalNamespace::SelectRegionViewController_Region, localizationKey: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
