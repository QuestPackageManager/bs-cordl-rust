use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+SegmentedControlCell")]
cordl_type! {
    #[il2cpp("HMUI", "SegmentedControlCell", feature = "HMUI+SegmentedControlCell")]
    class SegmentedControlCell: crate::HMUI::SelectableCell, fields_at = 0x64, marker = UnityObject {
        fields {
            pub _cellNumber_k__BackingField: i32,
            pub _segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>,
        }
        methods {
            virtual(21) fn InternalToggle();
            ctor fn New();
            inst fn SegmentedControlSetup(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellNumber: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_cellNumber() -> i32;
            inst fn set_cellNumber(value: i32);
        }
    }
}
