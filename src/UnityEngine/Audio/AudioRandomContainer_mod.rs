use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioRandomContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioRandomContainer", feature = "UnityEngine+Audio+AudioRandomContainer")]
    class AudioRandomContainer: crate::UnityEngine::Audio::AudioResource, marker = UnityObject {
        implements {
            crate::UnityEngine::Audio::GeneratorInstance_ICapabilities,
            crate::UnityEngine::Audio::IAudioGenerator,
        }
        types {
            #[cfg(feature = "UnityEngine+Audio+AudioRandomContainer+ChangeEventType")]
            pub ChangeEventType = crate::UnityEngine::Audio::AudioRandomContainer_ChangeEventType;
        }
        methods {
            static fn Internal_Create(_cordl_self: __il::Gc<crate::UnityEngine::Audio::AudioRandomContainer>);
            ctor fn New();
            inst fn NotifyObservers(eventType: crate::UnityEngine::Audio::AudioRandomContainer_ChangeEventType);
            static fn NotifyObservers_Injected(_unity_self: crate::System::IntPtr, eventType: crate::UnityEngine::Audio::AudioRandomContainer_ChangeEventType);
            inst fn UnityEngine_Audio_GeneratorInstance_ICapabilities_get_isFinite() -> bool = "UnityEngine.Audio.GeneratorInstance.ICapabilities.get_isFinite";
            inst fn UnityEngine_Audio_GeneratorInstance_ICapabilities_get_isRealtime() -> bool = "UnityEngine.Audio.GeneratorInstance.ICapabilities.get_isRealtime";
            inst fn UnityEngine_Audio_GeneratorInstance_ICapabilities_get_length() -> crate::System::Nullable_1<crate::Unity::IntegerTime::DiscreteTime> = "UnityEngine.Audio.GeneratorInstance.ICapabilities.get_length";
            inst fn UnityEngine_Audio_IAudioGenerator_CreateInstance(context: crate::UnityEngine::Audio::ControlContext, nestedFormat: crate::System::Nullable_1<crate::UnityEngine::Audio::AudioFormat>, creationParameters: crate::UnityEngine::Audio::ProcessorInstance_CreationParameters) -> crate::UnityEngine::Audio::GeneratorInstance = "UnityEngine.Audio.IAudioGenerator.CreateInstance";
            inst fn _ctor() = ".ctor";
            inst fn get_automaticTriggerMode() -> crate::UnityEngine::Audio::AudioRandomContainerAutomaticTriggerMode;
            static fn get_automaticTriggerMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Audio::AudioRandomContainerAutomaticTriggerMode;
            inst fn get_automaticTriggerTime() -> f32;
            inst fn get_automaticTriggerTimeRandomizationEnabled() -> bool;
            static fn get_automaticTriggerTimeRandomizationEnabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_automaticTriggerTimeRandomizationRange() -> crate::UnityEngine::Vector2;
            static fn get_automaticTriggerTimeRandomizationRange_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn get_automaticTriggerTime_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_avoidRepeatingLast() -> i32;
            static fn get_avoidRepeatingLast_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_elements() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Audio::AudioContainerElement>>>;
            static fn get_elements_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Audio::AudioContainerElement>>>;
            inst fn get_loopCount() -> i32;
            inst fn get_loopCountRandomizationEnabled() -> bool;
            static fn get_loopCountRandomizationEnabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_loopCountRandomizationRange() -> crate::UnityEngine::Vector2;
            static fn get_loopCountRandomizationRange_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn get_loopCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_loopMode() -> crate::UnityEngine::Audio::AudioRandomContainerLoopMode;
            static fn get_loopMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Audio::AudioRandomContainerLoopMode;
            inst fn get_pitch() -> f32;
            inst fn get_pitchRandomizationEnabled() -> bool;
            static fn get_pitchRandomizationEnabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_pitchRandomizationRange() -> crate::UnityEngine::Vector2;
            static fn get_pitchRandomizationRange_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn get_pitch_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_playbackMode() -> crate::UnityEngine::Audio::AudioRandomContainerPlaybackMode;
            static fn get_playbackMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Audio::AudioRandomContainerPlaybackMode;
            inst fn get_triggerMode() -> crate::UnityEngine::Audio::AudioRandomContainerTriggerMode;
            static fn get_triggerMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Audio::AudioRandomContainerTriggerMode;
            inst fn get_volume() -> f32;
            inst fn get_volumeRandomizationEnabled() -> bool;
            static fn get_volumeRandomizationEnabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_volumeRandomizationRange() -> crate::UnityEngine::Vector2;
            static fn get_volumeRandomizationRange_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn get_volume_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_automaticTriggerMode(value: crate::UnityEngine::Audio::AudioRandomContainerAutomaticTriggerMode);
            static fn set_automaticTriggerMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Audio::AudioRandomContainerAutomaticTriggerMode);
            inst fn set_automaticTriggerTime(value: f32);
            inst fn set_automaticTriggerTimeRandomizationEnabled(value: bool);
            static fn set_automaticTriggerTimeRandomizationEnabled_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_automaticTriggerTimeRandomizationRange(value: crate::UnityEngine::Vector2);
            static fn set_automaticTriggerTimeRandomizationRange_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            static fn set_automaticTriggerTime_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_avoidRepeatingLast(value: i32);
            static fn set_avoidRepeatingLast_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_elements(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Audio::AudioContainerElement>>>);
            static fn set_elements_Injected(_unity_self: crate::System::IntPtr, value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Audio::AudioContainerElement>>>);
            inst fn set_loopCount(value: i32);
            inst fn set_loopCountRandomizationEnabled(value: bool);
            static fn set_loopCountRandomizationEnabled_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_loopCountRandomizationRange(value: crate::UnityEngine::Vector2);
            static fn set_loopCountRandomizationRange_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            static fn set_loopCount_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_loopMode(value: crate::UnityEngine::Audio::AudioRandomContainerLoopMode);
            static fn set_loopMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Audio::AudioRandomContainerLoopMode);
            inst fn set_pitch(value: f32);
            inst fn set_pitchRandomizationEnabled(value: bool);
            static fn set_pitchRandomizationEnabled_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_pitchRandomizationRange(value: crate::UnityEngine::Vector2);
            static fn set_pitchRandomizationRange_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            static fn set_pitch_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_playbackMode(value: crate::UnityEngine::Audio::AudioRandomContainerPlaybackMode);
            static fn set_playbackMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Audio::AudioRandomContainerPlaybackMode);
            inst fn set_triggerMode(value: crate::UnityEngine::Audio::AudioRandomContainerTriggerMode);
            static fn set_triggerMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Audio::AudioRandomContainerTriggerMode);
            inst fn set_volume(value: f32);
            inst fn set_volumeRandomizationEnabled(value: bool);
            static fn set_volumeRandomizationEnabled_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_volumeRandomizationRange(value: crate::UnityEngine::Vector2);
            static fn set_volumeRandomizationRange_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            static fn set_volume_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioRandomContainer+ChangeEventType")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioRandomContainer/ChangeEventType")]
    enum AudioRandomContainer_ChangeEventType: i32 {
        List = 2i32,
        Pitch = 1i32,
        Volume = 0i32,
    }
}
