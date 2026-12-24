use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicsDropdown")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicsDropdown", feature = "BeatmapCharacteristicsDropdown")]
    class BeatmapCharacteristicsDropdown: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _simpleTextDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapCharacteristic>>,
            pub _beatmapCharacteristics: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BeatmapCharacteristic>>,
            pub _notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>,
        }
        methods {
            inst fn GetSelectedBeatmapCharacteristic() -> crate::GlobalNamespace::BeatmapCharacteristic;
            inst fn HandleSimpleTextDropdownDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SelectCellWithBeatmapCharacteristic_BeatmapCharacteristic0(beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic) = "SelectCellWithBeatmapCharacteristic";
            inst fn SelectCellWithBeatmapCharacteristic_Il2CppString1(serializedName: __il::Gc<__il::Il2CppString>) = "SelectCellWithBeatmapCharacteristic";
            inst fn SetNotAllowedCharacteristics(notAllowedCharacteristics: __il::ByRef<__il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>>);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapCharacteristic>>);
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapCharacteristic>>);
        }
    }
}
