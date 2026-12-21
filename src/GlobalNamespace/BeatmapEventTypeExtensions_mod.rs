use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventTypeExtensions")]
cordl_type! {
    #[il2cpp("", "BeatmapEventTypeExtensions", feature = "BeatmapEventTypeExtensions")]
    class BeatmapEventTypeExtensions: __il::Il2CppObject {
        methods {
            static fn IsCoreLightIntensityChangeEvent(basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType) -> bool;
            static fn IsLightIntensityChangeEvent(basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType) -> bool;
        }
    }
}
