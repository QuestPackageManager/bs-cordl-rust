use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicSegmentedControlController")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicSegmentedControlController", feature = "BeatmapCharacteristicSegmentedControlController")]
    class BeatmapCharacteristicSegmentedControlController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _segmentedControl: __il::Gc<crate::HMUI::IconSegmentedControl>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub didSelectBeatmapCharacteristicEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSegmentedControlController>, crate::GlobalNamespace::BeatmapCharacteristic>>,
            pub _selectedBeatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic,
            pub _currentlyAvailableBeatmapCharacteristics: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BeatmapCharacteristic>>,
        }
        methods {
            inst fn Awake();
            inst fn HandleBeatmapCharacteristicSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellIdx: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetData(beatmapCharacteristics: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::BeatmapCharacteristic>>, selectedBeatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic, notAllowedCharacteristics: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::BeatmapCharacteristic>>);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSegmentedControlController>, crate::GlobalNamespace::BeatmapCharacteristic>>);
            inst fn get_selectedBeatmapCharacteristic() -> crate::GlobalNamespace::BeatmapCharacteristic;
            inst fn remove_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSegmentedControlController>, crate::GlobalNamespace::BeatmapCharacteristic>>);
        }
    }
}
