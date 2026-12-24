use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IconSegmentedControl")]
cordl_type! {
    #[il2cpp("HMUI", "IconSegmentedControl", feature = "HMUI+IconSegmentedControl")]
    class IconSegmentedControl: crate::HMUI::SegmentedControl, marker = UnityObject {
        implements {
            crate::HMUI::SegmentedControl_IDataSource,
        }
        fields {
            pub _iconSize: f32,
            pub _overrideCellSize: bool,
            pub _padding: f32,
            pub _hideCellBackground: bool,
            pub _firstCellPrefab: __il::Gc<crate::HMUI::IconSegmentedControlCell>,
            pub _lastCellPrefab: __il::Gc<crate::HMUI::IconSegmentedControlCell>,
            pub _middleCellPrefab: __il::Gc<crate::HMUI::IconSegmentedControlCell>,
            pub _singleCellPrefab: __il::Gc<crate::HMUI::IconSegmentedControlCell>,
            pub _dataItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::IconSegmentedControl_DataItem>>>,
            pub _isInitialized: bool,
        }
        types {
            #[cfg(feature = "HMUI+IconSegmentedControl+DataItem")]
            pub DataItem = crate::HMUI::IconSegmentedControl_DataItem;
        }
        methods {
            inst fn CellForCellNumber(cellNumber: i32) -> __il::Gc<crate::HMUI::SegmentedControlCell>;
            inst fn Init();
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn SetData(dataItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::IconSegmentedControl_DataItem>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+IconSegmentedControl+DataItem")]
cordl_type! {
    #[il2cpp("HMUI", "IconSegmentedControl/DataItem", feature = "HMUI+IconSegmentedControl+DataItem")]
    class IconSegmentedControl_DataItem: __il::Il2CppObject {
        fields {
            pub _icon_k__BackingField: __il::Gc<crate::UnityEngine::Sprite>,
            pub _hintText_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _interactable_k__BackingField: bool,
        }
        methods {
            ctor fn New(icon: __il::Gc<crate::UnityEngine::Sprite>, hintText: __il::Gc<__il::Il2CppString>, interactable: bool);
            inst fn _ctor(icon: __il::Gc<crate::UnityEngine::Sprite>, hintText: __il::Gc<__il::Il2CppString>, interactable: bool) = ".ctor";
            inst fn get_hintText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_icon() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_interactable() -> bool;
            inst fn set_hintText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_icon(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_interactable(value: bool);
        }
    }
}
