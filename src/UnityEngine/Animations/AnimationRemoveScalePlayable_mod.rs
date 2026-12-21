use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationRemoveScalePlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationRemoveScalePlayable", feature = "UnityEngine+Animations+AnimationRemoveScalePlayable")]
    struct AnimationRemoveScalePlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimationRemoveScalePlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32) -> crate::UnityEngine::Animations::AnimationRemoveScalePlayable;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn CreateHandleInternal(graph: crate::UnityEngine::Playables::PlayableGraph, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn CreateHandleInternal_Injected(graph: __il::ByRef<crate::UnityEngine::Playables::PlayableGraph>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn Equals(other: crate::UnityEngine::Animations::AnimationRemoveScalePlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn op_Implicit(playable: crate::UnityEngine::Animations::AnimationRemoveScalePlayable) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
