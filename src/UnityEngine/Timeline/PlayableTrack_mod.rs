use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+PlayableTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "PlayableTrack", feature = "UnityEngine+Timeline+PlayableTrack")]
    class PlayableTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(30) fn OnCreateClip(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>);
            inst fn _ctor() = ".ctor";
        }
    }
}
