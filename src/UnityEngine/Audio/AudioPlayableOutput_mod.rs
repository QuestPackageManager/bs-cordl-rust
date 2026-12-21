use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioPlayableOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioPlayableOutput", feature = "UnityEngine+Audio+AudioPlayableOutput")]
    struct AudioPlayableOutput {
        implements {
            crate::UnityEngine::Playables::IPlayableOutput,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableOutputHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, name: __il::Gc<__il::Il2CppString>, target: __il::Gc<crate::UnityEngine::AudioSource>) -> crate::UnityEngine::Audio::AudioPlayableOutput;
            inst fn GetEvaluateOnSeek() -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableOutputHandle;
            inst fn GetTarget() -> __il::Gc<crate::UnityEngine::AudioSource>;
            static fn InternalGetEvaluateOnSeek(output: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> bool;
            static fn InternalGetTarget(output: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> __il::Gc<crate::UnityEngine::AudioSource>;
            static fn InternalGetTarget_Injected(output: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> crate::System::IntPtr;
            static fn InternalSetEvaluateOnSeek(output: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, value: bool);
            static fn InternalSetTarget(output: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, target: __il::Gc<crate::UnityEngine::AudioSource>);
            static fn InternalSetTarget_Injected(output: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, target: crate::System::IntPtr);
            inst fn SetEvaluateOnSeek(value: bool);
            inst fn SetTarget(value: __il::Gc<crate::UnityEngine::AudioSource>);
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableOutputHandle) = ".ctor";
            static fn get_Null() -> crate::UnityEngine::Audio::AudioPlayableOutput;
            static fn op_Explicit(output: crate::UnityEngine::Playables::PlayableOutput) -> crate::UnityEngine::Audio::AudioPlayableOutput;
            static fn op_Implicit(output: crate::UnityEngine::Audio::AudioPlayableOutput) -> crate::UnityEngine::Playables::PlayableOutput;
        }
    }
}
