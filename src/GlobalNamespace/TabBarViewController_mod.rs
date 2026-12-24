use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TabBarViewController")]
cordl_type! {
    #[il2cpp("", "TabBarViewController", feature = "TabBarViewController")]
    class TabBarViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _segmentedControll: __il::Gc<crate::HMUI::TextSegmentedControl>,
            pub _contentSizeFilter: __il::Gc<crate::UnityEngine::UI::ContentSizeFitter>,
            pub _labels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TabBarViewController_TabBarItem>>>,
            pub _shouldReloadData: bool,
        }
        types {
            #[cfg(feature = "TabBarViewController+TabBarItem")]
            pub TabBarItem = crate::GlobalNamespace::TabBarViewController_TabBarItem;
        }
        methods {
            inst fn Clear();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellNumber: i32);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn SelectItem(index: i32);
            inst fn Setup(items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TabBarViewController_TabBarItem>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_selectedCellNumber() -> i32;
            inst fn get_sizeToFit() -> bool;
            inst fn set_sizeToFit(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_TabBarViewController+TabBarItem")]
cordl_type! {
    #[il2cpp("", "TabBarViewController/TabBarItem", feature = "TabBarViewController+TabBarItem")]
    class TabBarViewController_TabBarItem: __il::Il2CppObject {
        fields {
            pub title: __il::Gc<__il::Il2CppString>,
            pub action: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New(title: __il::Gc<__il::Il2CppString>, action: __il::Gc<crate::System::Action>);
            inst fn _ctor(title: __il::Gc<__il::Il2CppString>, action: __il::Gc<crate::System::Action>) = ".ctor";
        }
    }
}
