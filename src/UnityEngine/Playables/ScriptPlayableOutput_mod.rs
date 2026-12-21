use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+ScriptPlayableOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "ScriptPlayableOutput", feature = "UnityEngine+Playables+ScriptPlayableOutput")]
    struct ScriptPlayableOutput {
        implements {
            crate::UnityEngine::Playables::IPlayableOutput,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableOutputHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Playables::ScriptPlayableOutput;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableOutputHandle;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableOutputHandle) = ".ctor";
            static fn get_Null() -> crate::UnityEngine::Playables::ScriptPlayableOutput;
            static fn op_Implicit(output: crate::UnityEngine::Playables::ScriptPlayableOutput) -> crate::UnityEngine::Playables::PlayableOutput;
        }
    }
}
