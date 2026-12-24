use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IconAndTextSegmentedControl")]
cordl_type! {
    #[il2cpp("HMUI", "IconAndTextSegmentedControl", feature = "HMUI+IconAndTextSegmentedControl")]
    class IconAndTextSegmentedControl: crate::HMUI::SegmentedControl, marker = UnityObject {
        implements {
            crate::HMUI::SegmentedControl_IDataSource,
        }
        fields {
            pub _firstCellPrefab: __il::Gc<crate::HMUI::IconAndTextSegmentedControlCell>,
            pub _lastCellPrefab: __il::Gc<crate::HMUI::IconAndTextSegmentedControlCell>,
            pub _singleCellPrefab: __il::Gc<crate::HMUI::IconAndTextSegmentedControlCell>,
            pub _middleCellPrefab: __il::Gc<crate::HMUI::IconAndTextSegmentedControlCell>,
            pub _dataItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::IconAndTextSegmentedControl_DataItem>>>,
            pub _isInitialized: bool,
        }
        types {
            #[cfg(feature = "HMUI+IconAndTextSegmentedControl+DataItem")]
            pub DataItem = crate::HMUI::IconAndTextSegmentedControl_DataItem;
        }
        methods {
            inst fn CellForCellNumber(cellNumber: i32) -> __il::Gc<crate::HMUI::SegmentedControlCell>;
            inst fn Init();
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn SetData(dataItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::IconAndTextSegmentedControl_DataItem>>>);
            inst fn SetTextsActive(active: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+IconAndTextSegmentedControl+DataItem")]
cordl_type! {
    #[il2cpp("HMUI", "IconAndTextSegmentedControl/DataItem", feature = "HMUI+IconAndTextSegmentedControl+DataItem")]
    class IconAndTextSegmentedControl_DataItem: __il::Il2CppObject {
        fields {
            pub _icon_k__BackingField: __il::Gc<crate::UnityEngine::Sprite>,
            pub _text_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _interactable_k__BackingField: bool,
        }
        methods {
            ctor fn New(icon: __il::Gc<crate::UnityEngine::Sprite>, text: __il::Gc<__il::Il2CppString>, interactable: bool);
            inst fn _ctor(icon: __il::Gc<crate::UnityEngine::Sprite>, text: __il::Gc<__il::Il2CppString>, interactable: bool) = ".ctor";
            inst fn get_icon() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_interactable() -> bool;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_icon(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_interactable(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
