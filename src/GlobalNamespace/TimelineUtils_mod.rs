use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TimelineUtils")]
cordl_type! {
    #[il2cpp("", "TimelineUtils", feature = "TimelineUtils")]
    class TimelineUtils: __il::Il2CppObject {
        methods {
            static fn FindTrackAssetByName(timeline: __il::Gc<crate::UnityEngine::Timeline::TimelineAsset>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
        }
    }
}
