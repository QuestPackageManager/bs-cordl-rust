use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeLightIntensityTrack")]
cordl_type! {
    #[il2cpp("", "TubeLightIntensityTrack", feature = "TubeLightIntensityTrack")]
    class TubeLightIntensityTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
