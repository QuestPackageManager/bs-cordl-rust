use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SinglePositionTween")]
cordl_type! {
    #[il2cpp("", "SinglePositionTween", feature = "SinglePositionTween")]
    class SinglePositionTween: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub transformReference: crate::UnityEngine::ExposedReference_1<__il::Gc<crate::UnityEngine::Transform>>,
            pub _cordl_template: __il::Gc<crate::GlobalNamespace::CustomTweenBehaviour>,
        }
        methods {
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
        }
    }
}
