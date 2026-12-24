use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDifficultySegmentedControlController")]
cordl_type! {
    #[il2cpp("", "BeatmapDifficultySegmentedControlController", feature = "BeatmapDifficultySegmentedControlController")]
    class BeatmapDifficultySegmentedControlController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _difficultySegmentedControl: __il::Gc<crate::HMUI::TextSegmentedControl>,
            pub didSelectDifficultyEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapDifficultySegmentedControlController>, crate::GlobalNamespace::BeatmapDifficulty>>,
            pub _difficulties: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BeatmapDifficulty>>,
            pub _selectedDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
        }
        methods {
            inst fn Awake();
            inst fn GetClosestDifficultyIndex(searchDifficulty: crate::GlobalNamespace::BeatmapDifficulty) -> i32;
            inst fn HandleDifficultySegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellIdx: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetData(difficultyBeatmaps: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::BeatmapDifficulty>>, selectedDifficulty: crate::GlobalNamespace::BeatmapDifficulty, allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectDifficultyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapDifficultySegmentedControlController>, crate::GlobalNamespace::BeatmapDifficulty>>);
            inst fn get_selectedDifficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn remove_didSelectDifficultyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapDifficultySegmentedControlController>, crate::GlobalNamespace::BeatmapDifficulty>>);
        }
    }
}
