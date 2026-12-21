use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineClipExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineClipExtensions", feature = "UnityEngine+Timeline+TimelineClipExtensions")]
    class TimelineClipExtensions: __il::Il2CppObject {
        methods {
            static fn MoveToTrack(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, destinationTrack: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            static fn MoveToTrack_Impl(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, destinationTrack: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, asset: __il::Gc<crate::UnityEngine::Object>, parentTrack: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            static fn TryMoveToTrack(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, destinationTrack: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>) -> bool;
        }
    }
}
