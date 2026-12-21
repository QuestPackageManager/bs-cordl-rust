use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+GameAnalyticsBeatmapPracticeSettings"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "GameAnalyticsBeatmapPracticeSettings", feature = "BeatSaber+Analytics+Gameplay+EventSenders+GameAnalyticsBeatmapPracticeSettings")]
    class GameAnalyticsBeatmapPracticeSettings: __il::Il2CppObject {
        fields {
            pub startSongTime: f32,
            pub songSpeedMul: f32,
            pub startInAdvanceAndClearNotes: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
