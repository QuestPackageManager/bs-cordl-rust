use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationOffsetPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationOffsetPlayable", feature = "UnityEngine+Animations+AnimationOffsetPlayable")]
    struct AnimationOffsetPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimationOffsetPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, inputCount: i32) -> crate::UnityEngine::Animations::AnimationOffsetPlayable;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, inputCount: i32) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn CreateHandleInternal(graph: crate::UnityEngine::Playables::PlayableGraph, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn CreateHandleInternal_Injected(graph: __il::ByRef<crate::UnityEngine::Playables::PlayableGraph>, position: __il::ByRef<crate::UnityEngine::Vector3>, rotation: __il::ByRef<crate::UnityEngine::Quaternion>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn Equals(other: crate::UnityEngine::Animations::AnimationOffsetPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn op_Implicit(playable: crate::UnityEngine::Animations::AnimationOffsetPlayable) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
