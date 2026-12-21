use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+GameAnalyticsGameplayModifiers"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "GameAnalyticsGameplayModifiers", feature = "BeatSaber+Analytics+Gameplay+EventSenders+GameAnalyticsGameplayModifiers")]
    class GameAnalyticsGameplayModifiers: __il::Il2CppObject {
        fields {
            pub none: bool,
            pub batteryEnergy: bool,
            pub noFail: bool,
            pub instaFail: bool,
            pub noObstacles: bool,
            pub noBombs: bool,
            pub fastNotes: bool,
            pub strictAngles: bool,
            pub disappearingArrows: bool,
            pub fasterSong: bool,
            pub slowerSong: bool,
            pub noArrows: bool,
            pub ghostNotes: bool,
            pub superFastSong: bool,
            pub proMode: bool,
            pub zenMode: bool,
            pub smallCubes: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
