use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDifficultyDropdown")]
cordl_type! {
    #[il2cpp("", "BeatmapDifficultyDropdown", feature = "BeatmapDifficultyDropdown")]
    class BeatmapDifficultyDropdown: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _simpleTextDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub _beatmapDifficultyData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::BeatmapDifficultyMask, __il::Gc<__il::Il2CppString>>>>>,
            pub _includeAllDifficulties_k__BackingField: bool,
        }
        methods {
            inst fn GetIdxForBeatmapDifficultyMask(beatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask) -> i32;
            inst fn GetSelectedBeatmapDifficultyMask() -> crate::GlobalNamespace::BeatmapDifficultyMask;
            inst fn HandleSimpleTextDropdownDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SelectCellWithBeatmapDifficultyMask(beatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn get_beatmapDifficultyData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::BeatmapDifficultyMask, __il::Gc<__il::Il2CppString>>>>>;
            inst fn get_includeAllDifficulties() -> bool;
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn set_includeAllDifficulties(value: bool);
        }
    }
}
