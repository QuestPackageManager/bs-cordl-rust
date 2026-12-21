use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+MissionObjectiveType")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "MissionObjectiveType")]
    enum MissionObjectiveType: i32 {
        BadCuts = 0i32,
        Combo = 1i32,
        FullCombo = 2i32,
        HandsMovement = 3i32,
        Miss = 4i32,
        Score = 5i32,
    }
}
