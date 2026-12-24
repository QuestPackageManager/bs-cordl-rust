use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+IPlayableAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "IPlayableAsset", feature = "UnityEngine+Playables+IPlayableAsset")]
    interface IPlayableAsset, contract = IPlayableAsset_Methods {
        methods {
            virtual(0) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, owner: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            virtual(1) fn get_duration() -> f64;
        }
    }
}
