use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectLevelCategoryViewController")]
cordl_type! {
    #[il2cpp("", "SelectLevelCategoryViewController", feature = "SelectLevelCategoryViewController")]
    class SelectLevelCategoryViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _allLevelCategoryInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategoryInfo>>>,
            pub _levelFilterCategoryIconSegmentedControl: __il::Gc<crate::HMUI::IconSegmentedControl>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub didSelectLevelCategoryEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SelectLevelCategoryViewController>, crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory>>,
            pub _prevSelectedLevelCategory: crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory,
            pub _levelCategoryInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategoryInfo>>>,
        }
        types {
            #[cfg(feature = "SelectLevelCategoryViewController+LevelCategory")]
            pub LevelCategory = crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory;
            #[cfg(feature = "SelectLevelCategoryViewController+LevelCategoryInfo")]
            pub LevelCategoryInfo = crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategoryInfo;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn LevelFilterCategoryIconSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, index: i32);
            ctor fn New();
            inst fn Setup(selectedCategory: crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory, enabledLevelCategories: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory>>);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectLevelCategoryEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SelectLevelCategoryViewController>, crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory>>);
            inst fn get_selectedLevelCategory() -> crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory;
            inst fn remove_didSelectLevelCategoryEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SelectLevelCategoryViewController>, crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory>>);
        }
    }
}
#[cfg(feature = "cordl_class_SelectLevelCategoryViewController+LevelCategory")]
cordl_type! {
    #[il2cpp("", "SelectLevelCategoryViewController/LevelCategory")]
    enum SelectLevelCategoryViewController_LevelCategory: i32 {
        All = 4i32,
        CustomSongs = 2i32,
        Favorites = 3i32,
        MusicPacks = 1i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_SelectLevelCategoryViewController+LevelCategoryInfo")]
cordl_type! {
    #[il2cpp("", "SelectLevelCategoryViewController/LevelCategoryInfo", feature = "SelectLevelCategoryViewController+LevelCategoryInfo")]
    class SelectLevelCategoryViewController_LevelCategoryInfo: __il::Il2CppObject {
        fields {
            pub levelCategory: crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory,
            pub localizedKey: __il::Gc<__il::Il2CppString>,
            pub categoryIcon: __il::Gc<crate::UnityEngine::Sprite>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
