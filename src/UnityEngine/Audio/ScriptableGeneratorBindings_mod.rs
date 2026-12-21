use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ScriptableGeneratorBindings")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ScriptableGeneratorBindings", feature = "UnityEngine+Audio+ScriptableGeneratorBindings")]
    class ScriptableGeneratorBindings: __il::Il2CppObject {
        methods {
            static fn InitializeGeneratorHandle(header: __il::Gc<__il::Il2CppObject>, control: __il::Gc<__il::Il2CppObject>, nestedConfiguration: __il::Gc<__il::Il2CppObject>, flags: crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags);
            static fn InstantiateGeneratorFromObject(generatorObjectDefinition: __il::Gc<crate::UnityEngine::Object>, control: __il::ByRefMut<crate::UnityEngine::Audio::ControlHeader>, runtimeHandle: __il::ByRefMut<crate::UnityEngine::Audio::GeneratorInstance>);
            static fn InternalInitializeGeneratorHandle(header: __il::Gc<__il::Il2CppObject>, control: __il::Gc<__il::Il2CppObject>, nestedConfiguration: __il::Gc<__il::Il2CppObject>, flags: crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags);
        }
    }
}
