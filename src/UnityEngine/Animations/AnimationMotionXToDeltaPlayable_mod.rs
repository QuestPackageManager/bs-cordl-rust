use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationMotionXToDeltaPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationMotionXToDeltaPlayable", feature = "UnityEngine+Animations+AnimationMotionXToDeltaPlayable")]
    struct AnimationMotionXToDeltaPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimationMotionXToDeltaPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph) -> crate::UnityEngine::Animations::AnimationMotionXToDeltaPlayable;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn CreateHandleInternal(graph: crate::UnityEngine::Playables::PlayableGraph, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn CreateHandleInternal_Injected(graph: __il::ByRef<crate::UnityEngine::Playables::PlayableGraph>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn Equals(other: crate::UnityEngine::Animations::AnimationMotionXToDeltaPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn SetAbsoluteMotion(value: bool);
            static fn SetAbsoluteMotionInternal(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, value: bool);
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn op_Implicit(playable: crate::UnityEngine::Animations::AnimationMotionXToDeltaPlayable) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
