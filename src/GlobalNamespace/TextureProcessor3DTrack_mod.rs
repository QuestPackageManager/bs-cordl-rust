use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextureProcessor3DTrack")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3DTrack", feature = "TextureProcessor3DTrack")]
    class TextureProcessor3DTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        methods {
            virtual(24) fn CreateTrackMixer(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, inputCount: i32) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
