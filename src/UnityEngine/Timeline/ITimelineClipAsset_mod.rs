use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ITimelineClipAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ITimelineClipAsset", feature = "UnityEngine+Timeline+ITimelineClipAsset")]
    interface ITimelineClipAsset, contract = ITimelineClipAsset_Methods {
        methods {
            virtual(0) fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
        }
    }
}
