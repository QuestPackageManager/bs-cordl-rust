use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+Events+SpaceshipLoggerNames")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.Events", "SpaceshipLoggerNames", feature = "BeatSaber+Analytics+Gameplay+Events+SpaceshipLoggerNames")]
    class SpaceshipLoggerNames: __il::Il2CppObject {
        consts {
            Custom: &'static str = "OCSpaceshipFirstPartyCustomEventsFunctionalLogger";
            Metric: &'static str = "OCSpaceshipFirstPartyMetricEventsFunctionalLogger";
            Segment: &'static str = "OCSpaceshipFirstPartySegmentEventsFunctionalLogger";
        }
    }
}
