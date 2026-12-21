use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicsViewController")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicsViewController", feature = "BeatmapCharacteristicsViewController")]
    class BeatmapCharacteristicsViewController: crate::HMUI::ViewController {
        fields {
            pub _beatmapCharacteristicsTableView: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicsTableView>,
            pub didSelectBeatmapCharacteristicEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _selectedBeatmapCharacteristicNum: i32,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleBeatmapCharacteristicsTableViewDidSelecteCharacteristic(beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>);
            ctor fn New();
            inst fn SetData(beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>, selectedCharacteristicNum: i32);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
            inst fn get_beatmapCharacteristicCollection() -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>;
            inst fn get_selectedBeatmapCharacteristic() -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn remove_didSelectBeatmapCharacteristicEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
        }
    }
}
