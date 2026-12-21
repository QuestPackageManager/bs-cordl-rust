use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationClipPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationClipPlayable", feature = "UnityEngine+Animations+AnimationClipPlayable")]
    struct AnimationClipPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimationClipPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, clip: __il::Gc<crate::UnityEngine::AnimationClip>) -> crate::UnityEngine::Animations::AnimationClipPlayable;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph, clip: __il::Gc<crate::UnityEngine::AnimationClip>) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn CreateHandleInternal(graph: crate::UnityEngine::Playables::PlayableGraph, clip: __il::Gc<crate::UnityEngine::AnimationClip>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn CreateHandleInternal_Injected(graph: __il::ByRef<crate::UnityEngine::Playables::PlayableGraph>, clip: crate::System::IntPtr, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn Equals(other: crate::UnityEngine::Animations::AnimationClipPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn SetApplyFootIK(value: bool);
            static fn SetApplyFootIKInternal(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, value: bool);
            inst fn SetLoopTime(value: bool);
            static fn SetLoopTimeInternal(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, value: bool);
            inst fn SetOverrideLoopTime(value: bool);
            static fn SetOverrideLoopTimeInternal(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, value: bool);
            inst fn SetRemoveStartOffset(value: bool);
            static fn SetRemoveStartOffsetInternal(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, value: bool);
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn op_Implicit(playable: crate::UnityEngine::Animations::AnimationClipPlayable) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
