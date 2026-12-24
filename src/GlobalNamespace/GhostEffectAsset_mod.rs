use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GhostEffectAsset")]
cordl_type! {
    #[il2cpp("", "GhostEffectAsset", feature = "GhostEffectAsset")]
    class GhostEffectAsset: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub _ghostEffectType: crate::GlobalNamespace::GhostEffectBehaviour_GhostEffectType,
            pub arrayReference: crate::UnityEngine::ExposedReference_1<__il::Gc<crate::GlobalNamespace::TimelineArrayReference>>,
            pub _cordl_template: __il::Gc<crate::GlobalNamespace::GhostEffectBehaviour>,
        }
        methods {
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
        }
    }
}
