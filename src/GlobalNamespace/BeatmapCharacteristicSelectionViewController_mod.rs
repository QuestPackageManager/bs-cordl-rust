use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicSelectionViewController")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicSelectionViewController", feature = "BeatmapCharacteristicSelectionViewController")]
    class BeatmapCharacteristicSelectionViewController: crate::HMUI::ViewController {
        fields {
            pub _beatmapCharacteristicSegmentedControl: __il::Gc<crate::HMUI::IconSegmentedControl>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub didSelectBeatmapCharacteristicEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSelectionViewController>, __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub _selectedBeatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleBeatmapCharacteristicSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellNumber: i32);
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSelectionViewController>, __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
            inst fn get_selectedBeatmapCharacteristic() -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn remove_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSelectionViewController>, __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
        }
    }
}
