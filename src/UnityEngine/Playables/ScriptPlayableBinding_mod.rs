use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+ScriptPlayableBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "ScriptPlayableBinding", feature = "UnityEngine+Playables+ScriptPlayableBinding")]
    class ScriptPlayableBinding: __il::Il2CppObject {
        methods {
            static fn Create(name: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::UnityEngine::Object>, _cordl_type: __il::Gc<crate::System::Type>) -> crate::UnityEngine::Playables::PlayableBinding;
            static fn CreateScriptOutput(graph: crate::UnityEngine::Playables::PlayableGraph, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Playables::PlayableOutput;
        }
    }
}
