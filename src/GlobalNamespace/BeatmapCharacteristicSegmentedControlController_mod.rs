use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicSegmentedControlController")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicSegmentedControlController", feature = "BeatmapCharacteristicSegmentedControlController")]
    class BeatmapCharacteristicSegmentedControlController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _segmentedControl: __il::Gc<crate::HMUI::IconSegmentedControl>,
            pub didSelectBeatmapCharacteristicEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSegmentedControlController>, __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub _selectedBeatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub _currentlyAvailableBeatmapCharacteristics: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
        }
        methods {
            inst fn Awake();
            inst fn HandleBeatmapCharacteristicSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellIdx: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetData(beatmapCharacteristics: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>, selectedBeatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, notAllowedCharacteristics: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSegmentedControlController>, __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
            inst fn get_selectedBeatmapCharacteristic() -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn remove_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSegmentedControlController>, __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
        }
    }
}
