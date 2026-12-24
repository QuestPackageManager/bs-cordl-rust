use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance", feature = "UnityEngine+Audio+GeneratorInstance")]
    struct GeneratorInstance {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Audio::GeneratorInstance>,
        }
        fields {
            pub m_ProcessorInstance: crate::UnityEngine::Audio::ProcessorInstance,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+Arguments")]
            pub Arguments = crate::UnityEngine::Audio::GeneratorInstance_Arguments;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+Configuration")]
            pub Configuration = crate::UnityEngine::Audio::GeneratorInstance_Configuration;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+GeneratorHeader")]
            pub GeneratorHeader = crate::UnityEngine::Audio::GeneratorInstance_GeneratorHeader;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+ICapabilities")]
            ICapabilities = crate::UnityEngine::Audio::GeneratorInstance_ICapabilities;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+IControl_1")]
            IControl_1<TRealtime> = crate::UnityEngine::Audio::GeneratorInstance_IControl_1<TRealtime>;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+IProcessor")]
            IProcessor = crate::UnityEngine::Audio::GeneratorInstance_IProcessor;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+IRealtime")]
            IRealtime = crate::UnityEngine::Audio::GeneratorInstance_IRealtime;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+Properties")]
            pub Properties = crate::UnityEngine::Audio::GeneratorInstance_Properties;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+Result")]
            pub Result = crate::UnityEngine::Audio::GeneratorInstance_Result;
            #[cfg(feature = "UnityEngine+Audio+GeneratorInstance+Setup")]
            pub Setup = crate::UnityEngine::Audio::GeneratorInstance_Setup;
        }
        methods {
            inst fn Configure(context: crate::UnityEngine::Audio::ControlContext, format: __il::ByRef<crate::UnityEngine::Audio::AudioFormat>);
            inst fn Equals_GeneratorInstance0(other: crate::UnityEngine::Audio::GeneratorInstance) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Process(context: crate::UnityEngine::Audio::RealtimeContext, buffer: crate::UnityEngine::Audio::ChannelBuffer, args: crate::UnityEngine::Audio::GeneratorInstance_Arguments) -> crate::UnityEngine::Audio::GeneratorInstance_Result;
            inst fn Update(context: crate::UnityEngine::Audio::ControlContext);
            inst fn _ctor(header: __il::Gc<__il::Il2CppObject>) = ".ctor";
            static fn op_Equality(a: crate::UnityEngine::Audio::GeneratorInstance, b: crate::UnityEngine::Audio::GeneratorInstance) -> bool;
            static fn op_Implicit(generatorInstance: __il::ByRef<crate::UnityEngine::Audio::GeneratorInstance>) -> crate::UnityEngine::Audio::ProcessorInstance;
            static fn op_Inequality(a: crate::UnityEngine::Audio::GeneratorInstance, b: crate::UnityEngine::Audio::GeneratorInstance) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+Arguments")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/Arguments", feature = "UnityEngine+Audio+GeneratorInstance+Arguments")]
    struct GeneratorInstance_Arguments {
        fields {
            pub Speed: f32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+Configuration")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/Configuration", feature = "UnityEngine+Audio+GeneratorInstance+Configuration")]
    struct GeneratorInstance_Configuration {
        fields {
            pub Setup: crate::UnityEngine::Audio::GeneratorInstance_Setup,
            pub Properties: crate::UnityEngine::Audio::GeneratorInstance_Properties,
            pub ReportedLength: crate::Unity::IntegerTime::DiscreteTime,
            pub IsFinite: bool,
            pub IsRealtime: bool,
            pub HasKnownLength: bool,
        }
        methods {
            inst fn get_isFinite() -> bool;
            inst fn get_isRealtime() -> bool;
            inst fn get_length() -> crate::System::Nullable_1<crate::Unity::IntegerTime::DiscreteTime>;
            inst fn get_properties() -> crate::UnityEngine::Audio::GeneratorInstance_Properties;
            inst fn get_setup() -> crate::UnityEngine::Audio::GeneratorInstance_Setup;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+GeneratorHeader")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/GeneratorHeader", feature = "UnityEngine+Audio+GeneratorInstance+GeneratorHeader")]
    struct GeneratorInstance_GeneratorHeader {
        fields {
            pub Processor: crate::UnityEngine::Audio::ProcessorHeader,
            pub Configuration: crate::UnityEngine::Audio::GeneratorInstance_Configuration,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+ICapabilities")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/ICapabilities", feature = "UnityEngine+Audio+GeneratorInstance+ICapabilities")]
    interface GeneratorInstance_ICapabilities, contract = GeneratorInstance_ICapabilities_Methods {
        methods {
            virtual(0) fn get_isFinite() -> bool;
            virtual(1) fn get_isRealtime() -> bool;
            virtual(2) fn get_length() -> crate::System::Nullable_1<crate::Unity::IntegerTime::DiscreteTime>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+IControl_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/IControl`1", feature = "UnityEngine+Audio+GeneratorInstance+IControl_1")]
    interface GeneratorInstance_IControl_1<TRealtime>, contract = GeneratorInstance_IControl_1_Methods {
        implements {
            crate::UnityEngine::Audio::ProcessorInstance_IControl_1<TRealtime>,
        }
        methods {
            virtual(0) fn Configure(context: crate::UnityEngine::Audio::ControlContext, realtime: __il::ByRefMut<TRealtime>, format: __il::ByRef<crate::UnityEngine::Audio::AudioFormat>, setup: __il::ByRefMut<crate::UnityEngine::Audio::GeneratorInstance_Setup>, properties: __il::ByRefMut<crate::UnityEngine::Audio::GeneratorInstance_Properties>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+IProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/IProcessor", feature = "UnityEngine+Audio+GeneratorInstance+IProcessor")]
    interface GeneratorInstance_IProcessor, contract = GeneratorInstance_IProcessor_Methods {}
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+IRealtime")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/IRealtime", feature = "UnityEngine+Audio+GeneratorInstance+IRealtime")]
    interface GeneratorInstance_IRealtime, contract = GeneratorInstance_IRealtime_Methods {
        implements {
            crate::UnityEngine::Audio::GeneratorInstance_ICapabilities,
            crate::UnityEngine::Audio::ProcessorInstance_IRealtime,
        }
        methods {
            virtual(0) fn Process(context: __il::ByRef<crate::UnityEngine::Audio::RealtimeContext>, pipe: crate::UnityEngine::Audio::ProcessorInstance_Pipe, buffer: crate::UnityEngine::Audio::ChannelBuffer, args: crate::UnityEngine::Audio::GeneratorInstance_Arguments) -> crate::UnityEngine::Audio::GeneratorInstance_Result;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+Properties")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/Properties", feature = "UnityEngine+Audio+GeneratorInstance+Properties")]
    struct GeneratorInstance_Properties {
        fields {
            pub m_Reserved: u8,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+Result")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/Result", feature = "UnityEngine+Audio+GeneratorInstance+Result")]
    struct GeneratorInstance_Result {
        fields {
            pub m_ProcessedFrames: i32,
        }
        methods {
            inst fn get_processedFrames() -> i32;
            static fn op_Implicit(processedFrames: i32) -> crate::UnityEngine::Audio::GeneratorInstance_Result;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+GeneratorInstance+Setup")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "GeneratorInstance/Setup", feature = "UnityEngine+Audio+GeneratorInstance+Setup")]
    struct GeneratorInstance_Setup {
        fields {
            pub speakerMode: crate::UnityEngine::AudioSpeakerMode,
            pub sampleRate: i32,
        }
        methods {
            inst fn _ctor_AudioSpeakerMode_i32_0(speakerMode: crate::UnityEngine::AudioSpeakerMode, sampleRate: i32) = ".ctor";
            inst fn _ctor_ByRef1(fromFormat: __il::ByRef<crate::UnityEngine::Audio::AudioFormat>) = ".ctor";
        }
    }
}
