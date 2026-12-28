use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+BeatmapEventType")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataCommon", "BeatmapEventType")]
    enum BeatmapEventType: i32 {
        Event0 = 0i32,
        Event1 = 1i32,
        Event2 = 2i32,
        Event3 = 3i32,
        Event4 = 4i32,
        ColorBoostEventType = 5i32,
        Event6 = 6i32,
        Event7 = 7i32,
        Event8 = 8i32,
        Event9 = 9i32,
        Event10 = 10i32,
        Event11 = 11i32,
        Event12 = 12i32,
        Event13 = 13i32,
        EarlyRotationEventType = 14i32,
        Event15 = 15i32,
        Event16 = 16i32,
        Event17 = 17i32,
        Special0 = 40i32,
        Special1 = 41i32,
        Special2 = 42i32,
        Special3 = 43i32,
        BpmChange = 100i32,
        VoidEvent = -1i32,
        ;
        Event5 = ColorBoostEventType,
        LegacyBpmEventType = Event10,
        Event14 = EarlyRotationEventType,
        LateRotationEventType = Event15,
    }
}
