use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ControlTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ControlTrack", feature = "UnityEngine+Timeline+ControlTrack")]
    class ControlTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
