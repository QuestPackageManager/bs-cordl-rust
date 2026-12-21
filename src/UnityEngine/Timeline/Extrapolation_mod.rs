use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+Extrapolation")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "Extrapolation", feature = "UnityEngine+Timeline+Extrapolation")]
    class Extrapolation: __il::Il2CppObject {
        methods {
            static fn CalculateExtrapolationTimes(asset: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            static fn SortClipsByStartTime(clips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>;
        }
    }
}
