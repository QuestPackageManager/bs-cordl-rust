use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ControlContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ControlContext", feature = "UnityEngine+Audio+ControlContext")]
    struct ControlContext {
        implements {
            crate::UnityEngine::Audio::ProcessorInstance_IContext,
        }
        fields {
            pub m_Header: __il::Gc<__il::Il2CppObject>,
            pub m_Handle: crate::Unity::Audio::Handle,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+ControlContext+Manual")]
            pub Manual = crate::UnityEngine::Audio::ControlContext_Manual;
            #[cfg(feature = "UnityEngine+Audio+ControlContext+ProcessorCreationParameters")]
            pub ProcessorCreationParameters = crate::UnityEngine::Audio::ControlContext_ProcessorCreationParameters;
            #[cfg(feature = "UnityEngine+Audio+ControlContext+ProcessorUpdateSetting")]
            pub ProcessorUpdateSetting = crate::UnityEngine::Audio::ControlContext_ProcessorUpdateSetting;
        }
        methods {
            inst fn AllocateGenerator<TRealtime, TControl>(realtimeState: __il::ByRef<TRealtime>, controlState: __il::ByRef<TControl>, nestedFormat: crate::System::Nullable_1<crate::UnityEngine::Audio::AudioFormat>, creationParameters: __il::ByRef<crate::UnityEngine::Audio::ProcessorInstance_CreationParameters>) -> crate::UnityEngine::Audio::GeneratorInstance;
            inst fn AllocateRootOutput<TRealtime, TControl>(realtimeState: __il::ByRef<TRealtime>, controlState: __il::ByRef<TControl>, creationParameters: __il::ByRef<crate::UnityEngine::Audio::ProcessorInstance_CreationParameters>) -> crate::UnityEngine::Audio::RootOutputInstance;
            static fn CleanupHeader(header: __il::ByRefMut<crate::UnityEngine::Audio::ControlHeader>);
            inst fn Configure(generatorInstance: crate::UnityEngine::Audio::GeneratorInstance, format: __il::ByRef<crate::UnityEngine::Audio::AudioFormat>);
            static fn CreateManualControlContext(format: __il::ByRef<crate::UnityEngine::Audio::AudioFormat>) -> crate::UnityEngine::Audio::ControlContext_Manual;
            inst fn DestroyProcessor(processorInstance: crate::UnityEngine::Audio::ProcessorInstance);
            inst fn Destroy_GeneratorInstance0(generatorInstance: crate::UnityEngine::Audio::GeneratorInstance) = "Destroy";
            inst fn Destroy_RootOutputInstance1(rootOutputInstance: crate::UnityEngine::Audio::RootOutputInstance) = "Destroy";
            inst fn Exists(processorInstance: crate::UnityEngine::Audio::ProcessorInstance) -> bool;
            inst fn GetAvailableData(processorInstance: crate::UnityEngine::Audio::ProcessorInstance) -> crate::UnityEngine::Audio::ProcessorInstance_AvailableData;
            inst fn GetConfiguration(generatorInstance: crate::UnityEngine::Audio::GeneratorInstance) -> crate::UnityEngine::Audio::GeneratorInstance_Configuration;
            static fn InternalBeginManualMixFromControlContext(header: __il::Gc<__il::Il2CppObject>, dspTick: u64, resultContext: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn InternalCreateControlContext() -> __il::Gc<__il::Il2CppObject>;
            static fn InternalDestroyControlContext(header: __il::Gc<__il::Il2CppObject>);
            static fn InternalEndMixManualControlContext(header: __il::Gc<__il::Il2CppObject>, data: crate::System::Span_1<f32>);
            static fn InternalEndMixManualControlContext_Injected(header: __il::Gc<__il::Il2CppObject>, data: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn InternalGetBuiltInControlHeader() -> __il::Gc<__il::Il2CppObject>;
            static fn InternalSetConfigurationManualControlContext(header: __il::Gc<__il::Il2CppObject>, config: crate::UnityEngine::AudioConfiguration);
            static fn InternalSetConfigurationManualControlContext_Injected(header: __il::Gc<__il::Il2CppObject>, config: __il::ByRef<crate::UnityEngine::AudioConfiguration>);
            static fn InternalUpdateManualControlContext(header: __il::Gc<__il::Il2CppObject>);
            static fn InternalWaitForQueueFlush(header: __il::Gc<__il::Il2CppObject>);
            inst fn IsGenerator<TRealtime, TControl>(processorInstance: crate::UnityEngine::Audio::ProcessorInstance) -> bool;
            inst fn IsRootOutput<TRealtime, TControl>(processorInstance: crate::UnityEngine::Audio::ProcessorInstance) -> bool;
            inst fn SendData<T>(processorInstance: crate::UnityEngine::Audio::ProcessorInstance, data: __il::ByRef<T>);
            inst fn SendManagedMessage<T>(processorInstance: crate::UnityEngine::Audio::ProcessorInstance, message: T) -> crate::UnityEngine::Audio::ProcessorInstance_Response;
            inst fn SendMessage<T>(processorInstance: crate::UnityEngine::Audio::ProcessorInstance, message: __il::ByRefMut<T>) -> crate::UnityEngine::Audio::ProcessorInstance_Response;
            inst fn UnityEngine_Audio_ProcessorInstance_IContext_GetAvailableData(handle: crate::Unity::Audio::Handle) -> crate::UnityEngine::Audio::ProcessorInstance_AvailableData = "UnityEngine.Audio.ProcessorInstance.IContext.GetAvailableData";
            inst fn UnityEngine_Audio_ProcessorInstance_IContext_SendData(handle: crate::Unity::Audio::Handle, data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, align: i32, typehash: i64) -> bool = "UnityEngine.Audio.ProcessorInstance.IContext.SendData";
            inst fn Update(generatorInstance: crate::UnityEngine::Audio::GeneratorInstance);
            static fn WaitForBuiltInQueueFlush();
            inst fn _ctor(headerThatShouldBeOfResourceType: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Header() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsSystemWideReconfiguring() -> bool;
            static fn get_builtIn() -> crate::UnityEngine::Audio::ControlContext;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ControlContext+Manual")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ControlContext/Manual", feature = "UnityEngine+Audio+ControlContext+Manual")]
    struct ControlContext_Manual {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Context: crate::UnityEngine::Audio::ControlContext,
        }
        methods {
            inst fn BeginMix(dspTick: u64) -> crate::System::Nullable_1<crate::UnityEngine::Audio::RealtimeContext>;
            inst fn Dispose();
            inst fn EndMix(result: crate::UnityEngine::Audio::ChannelBuffer);
            inst fn SetConfiguration(format: __il::ByRef<crate::UnityEngine::Audio::AudioFormat>);
            inst fn Update();
            inst fn _ctor(context: __il::ByRef<crate::UnityEngine::Audio::ControlContext>) = ".ctor";
            inst fn get_context() -> crate::UnityEngine::Audio::ControlContext;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ControlContext+ProcessorCreationParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ControlContext/ProcessorCreationParameters", feature = "UnityEngine+Audio+ControlContext+ProcessorCreationParameters")]
    struct ControlContext_ProcessorCreationParameters, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ControlContext+ProcessorUpdateSetting")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ControlContext/ProcessorUpdateSetting", feature = "UnityEngine+Audio+ControlContext+ProcessorUpdateSetting")]
    struct ControlContext_ProcessorUpdateSetting, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
