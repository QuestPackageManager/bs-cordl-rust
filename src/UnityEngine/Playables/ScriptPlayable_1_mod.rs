use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+ScriptPlayable_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "ScriptPlayable`1", feature = "UnityEngine+Playables+ScriptPlayable_1")]
    struct ScriptPlayable_1<T> {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Playables::ScriptPlayable_1<T>>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn CloneScriptInstance(source: __il::Gc<crate::UnityEngine::Playables::IPlayableBehaviour>) -> __il::Gc<__il::Il2CppObject>;
            static fn CloneScriptInstanceFromEngineObject(source: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<__il::Il2CppObject>;
            static fn CloneScriptInstanceFromIClonable(source: __il::Gc<crate::System::ICloneable>) -> __il::Gc<__il::Il2CppObject>;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph, _cordl_template: T, inputCount: i32) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn CreateScriptInstance() -> __il::Gc<__il::Il2CppObject>;
            static fn Create_T_i32_1(graph: crate::UnityEngine::Playables::PlayableGraph, _cordl_template: T, inputCount: i32) -> crate::UnityEngine::Playables::ScriptPlayable_1<T> = "Create";
            static fn Create_i32_0(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32) -> crate::UnityEngine::Playables::ScriptPlayable_1<T> = "Create";
            inst fn Equals(other: crate::UnityEngine::Playables::ScriptPlayable_1<T>) -> bool;
            inst fn GetBehaviour() -> T;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn get_Null() -> crate::UnityEngine::Playables::ScriptPlayable_1<T>;
            static fn op_Explicit(playable: crate::UnityEngine::Playables::Playable) -> crate::UnityEngine::Playables::ScriptPlayable_1<T>;
            static fn op_Implicit(playable: crate::UnityEngine::Playables::ScriptPlayable_1<T>) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
