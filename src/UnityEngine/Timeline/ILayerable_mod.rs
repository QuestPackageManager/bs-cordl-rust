use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ILayerable")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ILayerable", feature = "UnityEngine+Timeline+ILayerable")]
    interface ILayerable, contract = ILayerable_Methods {
        methods {
            virtual(0) fn CreateLayerMixer(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, inputCount: i32) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
