use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicSelectionViewController")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicSelectionViewController", feature = "BeatmapCharacteristicSelectionViewController")]
    class BeatmapCharacteristicSelectionViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _beatmapCharacteristicSegmentedControl: __il::Gc<crate::HMUI::IconSegmentedControl>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub didSelectBeatmapCharacteristicEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSelectionViewController>, crate::GlobalNamespace::BeatmapCharacteristic>>,
            pub _selectedBeatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleBeatmapCharacteristicSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellNumber: i32);
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSelectionViewController>, crate::GlobalNamespace::BeatmapCharacteristic>>);
            inst fn get_selectedBeatmapCharacteristic() -> crate::GlobalNamespace::BeatmapCharacteristic;
            inst fn remove_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSelectionViewController>, crate::GlobalNamespace::BeatmapCharacteristic>>);
        }
    }
}
