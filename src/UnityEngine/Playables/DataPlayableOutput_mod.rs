use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+DataPlayableOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "DataPlayableOutput", feature = "UnityEngine+Playables+DataPlayableOutput")]
    struct DataPlayableOutput {
        implements {
            crate::UnityEngine::Playables::IPlayableOutput,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableOutputHandle,
        }
        methods {
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableOutputHandle;
            static fn Internal_CallOnPlayerChanged(handle: crate::UnityEngine::Playables::PlayableOutputHandle, previousPlayer: __il::Gc<__il::Il2CppObject>, currentPlayer: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableOutputHandle) = ".ctor";
        }
    }
}
