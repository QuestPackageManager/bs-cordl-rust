use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicsDropdown")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicsDropdown", feature = "BeatmapCharacteristicsDropdown")]
    class BeatmapCharacteristicsDropdown: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _simpleTextDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
        }
        methods {
            inst fn GetSelectedBeatmapCharacteristic() -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn HandleSimpleTextDropdownDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SelectCellWithBeatmapCharacteristic_BeatmapCharacteristicSO0(beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>) = "SelectCellWithBeatmapCharacteristic";
            inst fn SelectCellWithBeatmapCharacteristic_Il2CppString1(serializedName: __il::Gc<__il::Il2CppString>) = "SelectCellWithBeatmapCharacteristic";
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
        }
    }
}
