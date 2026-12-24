use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ArrayPositionTween")]
cordl_type! {
    #[il2cpp("", "ArrayPositionTween", feature = "ArrayPositionTween")]
    class ArrayPositionTween: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub arrayReference: crate::UnityEngine::ExposedReference_1<__il::Gc<crate::GlobalNamespace::TimelineArrayReference>>,
            pub elementDelay: f32,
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
