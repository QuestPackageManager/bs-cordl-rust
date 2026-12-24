use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeLightTrack")]
cordl_type! {
    #[il2cpp("", "TubeLightTrack", feature = "TubeLightTrack")]
    class TubeLightTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
