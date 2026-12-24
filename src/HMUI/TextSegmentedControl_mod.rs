use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TextSegmentedControl")]
cordl_type! {
    #[il2cpp("HMUI", "TextSegmentedControl", feature = "HMUI+TextSegmentedControl")]
    class TextSegmentedControl: crate::HMUI::SegmentedControl, marker = UnityObject {
        implements {
            crate::HMUI::SegmentedControl_IDataSource,
        }
        fields {
            pub _fontSize: f32,
            pub _overrideCellSize: bool,
            pub _fixedCellSize: bool,
            pub _fixedCellSizeAmount: f32,
            pub _padding: f32,
            pub _hideCellBackground: bool,
            pub _enableWordWrapping: bool,
            pub _textOverflowMode: crate::TMPro::TextOverflowModes,
            pub _firstCellPrefab: __il::Gc<crate::HMUI::TextSegmentedControlCell>,
            pub _lastCellPrefab: __il::Gc<crate::HMUI::TextSegmentedControlCell>,
            pub _singleCellPrefab: __il::Gc<crate::HMUI::TextSegmentedControlCell>,
            pub _middleCellPrefab: __il::Gc<crate::HMUI::TextSegmentedControlCell>,
            pub _texts: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>,
            pub _disabledIndexes: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
        }
        methods {
            inst fn CellForCellNumber(cellNumber: i32) -> __il::Gc<crate::HMUI::SegmentedControlCell>;
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn SetTexts(texts: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>, disabledIndexes: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
