use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AvatarColorTrack")]
cordl_type! {
    #[il2cpp("", "AvatarColorTrack", feature = "AvatarColorTrack")]
    class AvatarColorTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
