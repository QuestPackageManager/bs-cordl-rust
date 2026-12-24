use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+IAudioGenerator")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IAudioGenerator", feature = "UnityEngine+Audio+IAudioGenerator")]
    interface IAudioGenerator, contract = IAudioGenerator_Methods {
        implements {
            crate::UnityEngine::Audio::GeneratorInstance_ICapabilities,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+IAudioGenerator+Serializable")]
            pub Serializable = crate::UnityEngine::Audio::IAudioGenerator_Serializable;
        }
        methods {
            virtual(0) fn CreateInstance(context: crate::UnityEngine::Audio::ControlContext, nestedFormat: crate::System::Nullable_1<crate::UnityEngine::Audio::AudioFormat>, creationParameters: crate::UnityEngine::Audio::ProcessorInstance_CreationParameters) -> crate::UnityEngine::Audio::GeneratorInstance;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IAudioGenerator+Serializable")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "IAudioGenerator/Serializable", feature = "UnityEngine+Audio+IAudioGenerator+Serializable")]
    struct IAudioGenerator_Serializable {
        fields {
            pub Reference: __il::Gc<crate::UnityEngine::Object>,
        }
        methods {
            inst fn Get<T>() -> T;
            inst fn Set<T>(value: T);
            inst fn _ctor(audioGenerator: __il::Gc<crate::UnityEngine::Audio::IAudioGenerator>) = ".ctor";
            inst fn get_definition() -> __il::Gc<crate::UnityEngine::Audio::IAudioGenerator>;
            inst fn set_definition(value: __il::Gc<crate::UnityEngine::Audio::IAudioGenerator>);
        }
    }
}
