use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+RealtimeContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "RealtimeContext", feature = "UnityEngine+Audio+RealtimeContext")]
    struct RealtimeContext {
        implements {
            crate::UnityEngine::Audio::ProcessorInstance_IContext,
        }
        fields {
            pub Access: crate::UnityEngine::Audio::RealtimeAccess,
            pub m_DSPClock: u64,
        }
        methods {
            inst fn Process(generatorInstance: crate::UnityEngine::Audio::GeneratorInstance, buffer: crate::UnityEngine::Audio::ChannelBuffer, args: crate::UnityEngine::Audio::GeneratorInstance_Arguments) -> crate::UnityEngine::Audio::GeneratorInstance_Result;
            inst fn UnityEngine_Audio_ProcessorInstance_IContext_GetAvailableData(handle: crate::Unity::Audio::Handle) -> crate::UnityEngine::Audio::ProcessorInstance_AvailableData = "UnityEngine.Audio.ProcessorInstance.IContext.GetAvailableData";
            inst fn UnityEngine_Audio_ProcessorInstance_IContext_SendData(handle: crate::Unity::Audio::Handle, data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, align: i32, typehash: i64) -> bool = "UnityEngine.Audio.ProcessorInstance.IContext.SendData";
            inst fn get_dspTime() -> u64;
            inst fn get_isCreated() -> bool;
        }
    }
}
