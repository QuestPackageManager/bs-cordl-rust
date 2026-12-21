use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+BlendUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "BlendUtility", feature = "UnityEngine+Timeline+BlendUtility")]
    class BlendUtility: __il::Il2CppObject {
        methods {
            static fn ComputeBlendsFromOverlaps(clips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>);
            static fn Overlaps(blendOut: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, blendIn: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> bool;
            static fn UpdateClipIntersection(blendOutClip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, blendInClip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>);
        }
    }
}
