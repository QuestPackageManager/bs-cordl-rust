use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioClip")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioClip", feature = "UnityEngine+AudioClip")]
    class AudioClip: crate::UnityEngine::Audio::AudioResource, marker = UnityObject {
        implements {
            crate::UnityEngine::Audio::GeneratorInstance_ICapabilities,
            crate::UnityEngine::Audio::IAudioGenerator,
        }
        fields {
            pub m_PCMReaderCallback: __il::Gc<crate::UnityEngine::AudioClip_PCMReaderCallback>,
            pub m_PCMSetPositionCallback: __il::Gc<crate::UnityEngine::AudioClip_PCMSetPositionCallback>,
        }
        types {
            #[cfg(feature = "UnityEngine+AudioClip+PCMReaderCallback")]
            pub PCMReaderCallback = crate::UnityEngine::AudioClip_PCMReaderCallback;
            #[cfg(feature = "UnityEngine+AudioClip+PCMSetPositionCallback")]
            pub PCMSetPositionCallback = crate::UnityEngine::AudioClip_PCMSetPositionCallback;
        }
        methods {
            static fn Construct_Internal() -> __il::Gc<crate::UnityEngine::AudioClip>;
            static fn Construct_Internal_Injected() -> crate::System::IntPtr;
            inst fn CreateUserSound(name: __il::Gc<__il::Il2CppString>, lengthSamples: i32, channels: i32, frequency: i32, stream: bool);
            static fn CreateUserSound_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, lengthSamples: i32, channels: i32, frequency: i32, stream: bool);
            static fn Create_AudioClip_PCMReaderCallback4(name: __il::Gc<__il::Il2CppString>, lengthSamples: i32, channels: i32, frequency: i32, stream: bool, pcmreadercallback: __il::Gc<crate::UnityEngine::AudioClip_PCMReaderCallback>) -> __il::Gc<crate::UnityEngine::AudioClip> = "Create";
            static fn Create_AudioClip_PCMReaderCallback_AudioClip_PCMSetPositionCallback5(name: __il::Gc<__il::Il2CppString>, lengthSamples: i32, channels: i32, frequency: i32, stream: bool, pcmreadercallback: __il::Gc<crate::UnityEngine::AudioClip_PCMReaderCallback>, pcmsetpositioncallback: __il::Gc<crate::UnityEngine::AudioClip_PCMSetPositionCallback>) -> __il::Gc<crate::UnityEngine::AudioClip> = "Create";
            static fn Create_Il2CppString_i32_i32_i32__cordl_bool3(name: __il::Gc<__il::Il2CppString>, lengthSamples: i32, channels: i32, frequency: i32, stream: bool) -> __il::Gc<crate::UnityEngine::AudioClip> = "Create";
            static fn Create__cordl_bool0(name: __il::Gc<__il::Il2CppString>, lengthSamples: i32, channels: i32, frequency: i32, _3D: bool, stream: bool) -> __il::Gc<crate::UnityEngine::AudioClip> = "Create";
            static fn Create__cordl_bool_AudioClip_PCMReaderCallback1(name: __il::Gc<__il::Il2CppString>, lengthSamples: i32, channels: i32, frequency: i32, _3D: bool, stream: bool, pcmreadercallback: __il::Gc<crate::UnityEngine::AudioClip_PCMReaderCallback>) -> __il::Gc<crate::UnityEngine::AudioClip> = "Create";
            static fn Create__cordl_bool_AudioClip_PCMReaderCallback_AudioClip_PCMSetPositionCallback2(name: __il::Gc<__il::Il2CppString>, lengthSamples: i32, channels: i32, frequency: i32, _3D: bool, stream: bool, pcmreadercallback: __il::Gc<crate::UnityEngine::AudioClip_PCMReaderCallback>, pcmsetpositioncallback: __il::Gc<crate::UnityEngine::AudioClip_PCMSetPositionCallback>) -> __il::Gc<crate::UnityEngine::AudioClip> = "Create";
            static fn GetData_AudioClip_Span_1_i32_0(clip: __il::Gc<crate::UnityEngine::AudioClip>, data: crate::System::Span_1<f32>, samplesOffset: i32) -> bool = "GetData";
            inst fn GetData_Il2CppArray_i32_2(data: __il::Gc<__il::Il2CppArray<f32>>, offsetSamples: i32) -> bool = "GetData";
            static fn GetData_Injected(clip: crate::System::IntPtr, data: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, samplesOffset: i32) -> bool;
            inst fn GetData_Span_1_i32_1(data: crate::System::Span_1<f32>, offsetSamples: i32) -> bool = "GetData";
            inst fn GetName() -> __il::Gc<__il::Il2CppString>;
            static fn GetName_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn InvokePCMReaderCallback_Internal(data: __il::Gc<__il::Il2CppArray<f32>>);
            inst fn InvokePCMSetPositionCallback_Internal(position: i32);
            inst fn LoadAudioData() -> bool;
            static fn LoadAudioData_Injected(_unity_self: crate::System::IntPtr) -> bool;
            ctor fn New();
            static fn SetData_AudioClip_ReadOnlySpan_1_i32_0(clip: __il::Gc<crate::UnityEngine::AudioClip>, data: crate::System::ReadOnlySpan_1<f32>, samplesOffset: i32) -> bool = "SetData";
            inst fn SetData_Il2CppArray_i32_1(data: __il::Gc<__il::Il2CppArray<f32>>, offsetSamples: i32) -> bool = "SetData";
            static fn SetData_Injected(clip: crate::System::IntPtr, data: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, samplesOffset: i32) -> bool;
            inst fn SetData_ReadOnlySpan_1_i32_2(data: crate::System::ReadOnlySpan_1<f32>, offsetSamples: i32) -> bool = "SetData";
            inst fn UnityEngine_Audio_GeneratorInstance_ICapabilities_get_isFinite() -> bool = "UnityEngine.Audio.GeneratorInstance.ICapabilities.get_isFinite";
            inst fn UnityEngine_Audio_GeneratorInstance_ICapabilities_get_isRealtime() -> bool = "UnityEngine.Audio.GeneratorInstance.ICapabilities.get_isRealtime";
            inst fn UnityEngine_Audio_GeneratorInstance_ICapabilities_get_length() -> crate::System::Nullable_1<crate::Unity::IntegerTime::DiscreteTime> = "UnityEngine.Audio.GeneratorInstance.ICapabilities.get_length";
            inst fn UnityEngine_Audio_IAudioGenerator_CreateInstance(context: crate::UnityEngine::Audio::ControlContext, nestedFormat: crate::System::Nullable_1<crate::UnityEngine::Audio::AudioFormat>, parameters: crate::UnityEngine::Audio::ProcessorInstance_CreationParameters) -> crate::UnityEngine::Audio::GeneratorInstance = "UnityEngine.Audio.IAudioGenerator.CreateInstance";
            inst fn UnloadAudioData() -> bool;
            static fn UnloadAudioData_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn add_m_PCMReaderCallback(value: __il::Gc<crate::UnityEngine::AudioClip_PCMReaderCallback>);
            inst fn add_m_PCMSetPositionCallback(value: __il::Gc<crate::UnityEngine::AudioClip_PCMSetPositionCallback>);
            inst fn get_ambisonic() -> bool;
            static fn get_ambisonic_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_channels() -> i32;
            static fn get_channels_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_frequency() -> i32;
            static fn get_frequency_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_isReadyToPlay() -> bool;
            static fn get_isReadyToPlay_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_length() -> f32;
            static fn get_length_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_loadInBackground() -> bool;
            static fn get_loadInBackground_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_loadState() -> crate::UnityEngine::AudioDataLoadState;
            static fn get_loadState_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::AudioDataLoadState;
            inst fn get_loadType() -> crate::UnityEngine::AudioClipLoadType;
            static fn get_loadType_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::AudioClipLoadType;
            inst fn get_preloadAudioData() -> bool;
            static fn get_preloadAudioData_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_samples() -> i32;
            static fn get_samples_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn remove_m_PCMReaderCallback(value: __il::Gc<crate::UnityEngine::AudioClip_PCMReaderCallback>);
            inst fn remove_m_PCMSetPositionCallback(value: __il::Gc<crate::UnityEngine::AudioClip_PCMSetPositionCallback>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AudioClip+PCMReaderCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioClip/PCMReaderCallback", feature = "UnityEngine+AudioClip+PCMReaderCallback")]
    class AudioClip_PCMReaderCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(data: __il::Gc<__il::Il2CppArray<f32>>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AudioClip+PCMSetPositionCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioClip/PCMSetPositionCallback", feature = "UnityEngine+AudioClip+PCMSetPositionCallback")]
    class AudioClip_PCMSetPositionCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(position: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
