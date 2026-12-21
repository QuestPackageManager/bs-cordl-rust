use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableOutput", feature = "UnityEngine+Playables+PlayableOutput")]
    struct PlayableOutput {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Playables::PlayableOutput>,
            crate::UnityEngine::Playables::IPlayableOutput,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableOutputHandle,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Playables::PlayableOutput) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableOutputHandle;
            inst fn IsPlayableOutputOfType<T>() -> bool;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableOutputHandle) = ".ctor";
            static fn get_Null() -> crate::UnityEngine::Playables::PlayableOutput;
        }
    }
}
