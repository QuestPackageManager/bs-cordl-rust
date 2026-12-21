use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardViewController")]
cordl_type! {
    #[il2cpp("", "LeaderboardViewController", feature = "LeaderboardViewController")]
    class LeaderboardViewController: crate::HMUI::ViewController {
        methods {
            ctor fn New();
            virtual(13) fn RefreshLevelStats();
            virtual(12) fn SetData(previewDifficultyBeatmap: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn _ctor() = ".ctor";
        }
    }
}
