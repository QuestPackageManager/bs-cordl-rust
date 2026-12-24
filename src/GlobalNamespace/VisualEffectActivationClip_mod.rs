use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VisualEffectActivationClip")]
cordl_type! {
    #[il2cpp("", "VisualEffectActivationClip", feature = "VisualEffectActivationClip")]
    class VisualEffectActivationClip: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub activationBehavior: __il::Gc<crate::GlobalNamespace::VisualEffectActivationBehaviour>,
        }
        methods {
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, owner: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
        }
    }
}
