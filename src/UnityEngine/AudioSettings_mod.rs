use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioSettings", feature = "UnityEngine+AudioSettings")]
    class AudioSettings: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+AudioSettings+AudioConfigurationChangeHandler")]
            pub AudioConfigurationChangeHandler = crate::UnityEngine::AudioSettings_AudioConfigurationChangeHandler;
            #[cfg(feature = "UnityEngine+AudioSettings+Mobile")]
            pub Mobile = crate::UnityEngine::AudioSettings_Mobile;
        }
        methods {
            static fn GetConfiguration() -> crate::UnityEngine::AudioConfiguration;
            static fn GetConfiguration_Injected(ret: __il::ByRefMut<crate::UnityEngine::AudioConfiguration>);
            static fn GetSampleRate() -> i32;
            static fn GetSpatializerPluginName() -> __il::Gc<__il::Il2CppString>;
            static fn GetSpatializerPluginName_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn InvokeOnAudioConfigurationChanged(deviceWasChanged: bool);
            static fn InvokeOnAudioSystemShuttingDown();
            static fn InvokeOnAudioSystemStartedUp();
            static fn Reset(config: crate::UnityEngine::AudioConfiguration) -> bool;
            static fn SetConfiguration(config: crate::UnityEngine::AudioConfiguration) -> bool;
            static fn SetConfiguration_Injected(config: __il::ByRef<crate::UnityEngine::AudioConfiguration>) -> bool;
            static fn StartAudioOutput() -> bool;
            static fn StopAudioOutput() -> bool;
            static fn add_OnAudioConfigurationChanged(value: __il::Gc<crate::UnityEngine::AudioSettings_AudioConfigurationChangeHandler>);
            static fn get_dspTime() -> f64;
            static fn get_outputSampleRate() -> i32;
            static fn remove_OnAudioConfigurationChanged(value: __il::Gc<crate::UnityEngine::AudioSettings_AudioConfigurationChangeHandler>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AudioSettings+AudioConfigurationChangeHandler")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioSettings/AudioConfigurationChangeHandler", feature = "UnityEngine+AudioSettings+AudioConfigurationChangeHandler")]
    class AudioSettings_AudioConfigurationChangeHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(deviceWasChanged: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AudioSettings+Mobile")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioSettings/Mobile", feature = "UnityEngine+AudioSettings+Mobile")]
    class AudioSettings_Mobile: __il::Il2CppObject {
        methods {
            static fn InvokeIsStopAudioOutputOnMuteEnabled() -> bool;
            static fn InvokeOnMuteStateChanged(mute: bool);
            static fn StartAudioOutput();
            static fn StopAudioOutput();
            static fn get_muteState() -> bool;
            static fn get_stopAudioOutputOnMute() -> bool;
            static fn set_muteState(value: bool);
        }
    }
}
