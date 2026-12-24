use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomFogParamsAsset")]
cordl_type! {
    #[il2cpp("", "BloomFogParamsAsset", feature = "BloomFogParamsAsset")]
    class BloomFogParamsAsset: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub _template: __il::Gc<crate::GlobalNamespace::BloomFogParamsBehaviour>,
        }
        methods {
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
        }
    }
}
