use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineClipCapsExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineClipCapsExtensions", feature = "UnityEngine+Timeline+TimelineClipCapsExtensions")]
    class TimelineClipCapsExtensions: __il::Il2CppObject {
        methods {
            static fn HasAll(caps: crate::UnityEngine::Timeline::ClipCaps, flags: crate::UnityEngine::Timeline::ClipCaps) -> bool;
            static fn HasAny(caps: crate::UnityEngine::Timeline::ClipCaps, flags: crate::UnityEngine::Timeline::ClipCaps) -> bool;
            static fn SupportsBlending(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> bool;
            static fn SupportsClipIn(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> bool;
            static fn SupportsExtrapolation(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> bool;
            static fn SupportsLooping(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> bool;
            static fn SupportsSpeedMultiplier(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> bool;
        }
    }
}
