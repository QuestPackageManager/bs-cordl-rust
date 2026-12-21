use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationPlayableOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationPlayableOutput", feature = "UnityEngine+Animations+AnimationPlayableOutput")]
    struct AnimationPlayableOutput {
        implements {
            crate::UnityEngine::Playables::IPlayableOutput,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableOutputHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, name: __il::Gc<__il::Il2CppString>, target: __il::Gc<crate::UnityEngine::Animator>) -> crate::UnityEngine::Animations::AnimationPlayableOutput;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableOutputHandle;
            inst fn GetTarget() -> __il::Gc<crate::UnityEngine::Animator>;
            static fn InternalGetTarget(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> __il::Gc<crate::UnityEngine::Animator>;
            static fn InternalGetTarget_Injected(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> crate::System::IntPtr;
            static fn InternalSetTarget(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, target: __il::Gc<crate::UnityEngine::Animator>);
            static fn InternalSetTarget_Injected(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, target: crate::System::IntPtr);
            inst fn SetTarget(value: __il::Gc<crate::UnityEngine::Animator>);
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableOutputHandle) = ".ctor";
            static fn get_Null() -> crate::UnityEngine::Animations::AnimationPlayableOutput;
            static fn op_Explicit(output: crate::UnityEngine::Playables::PlayableOutput) -> crate::UnityEngine::Animations::AnimationPlayableOutput;
            static fn op_Implicit(output: crate::UnityEngine::Animations::AnimationPlayableOutput) -> crate::UnityEngine::Playables::PlayableOutput;
        }
    }
}
