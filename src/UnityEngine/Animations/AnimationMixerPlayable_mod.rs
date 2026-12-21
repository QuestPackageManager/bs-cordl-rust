use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationMixerPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationMixerPlayable", feature = "UnityEngine+Animations+AnimationMixerPlayable")]
    struct AnimationMixerPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimationMixerPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32) -> crate::UnityEngine::Animations::AnimationMixerPlayable;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn CreateHandleInternal(graph: crate::UnityEngine::Playables::PlayableGraph, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn CreateHandleInternal_Injected(graph: __il::ByRef<crate::UnityEngine::Playables::PlayableGraph>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn Equals(other: crate::UnityEngine::Animations::AnimationMixerPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn op_Implicit(playable: crate::UnityEngine::Animations::AnimationMixerPlayable) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
