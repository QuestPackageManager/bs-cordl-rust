use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayAudioOnGameEventController")]
cordl_type! {
    #[il2cpp("", "PlayAudioOnGameEventController", feature = "PlayAudioOnGameEventController")]
    class PlayAudioOnGameEventController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioClipQueue: __il::Gc<crate::GlobalNamespace::AudioClipQueue>,
            pub _eventAudioBindings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlayAudioOnGameEventController_EventAudioBinding>>>,
        }
        types {
            #[cfg(feature = "PlayAudioOnGameEventController+EventAudioBinding")]
            pub EventAudioBinding = crate::GlobalNamespace::PlayAudioOnGameEventController_EventAudioBinding;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayAudioOnGameEventController+EventAudioBinding")]
cordl_type! {
    #[il2cpp("", "PlayAudioOnGameEventController/EventAudioBinding", feature = "PlayAudioOnGameEventController+EventAudioBinding")]
    class PlayAudioOnGameEventController_EventAudioBinding: __il::Il2CppObject {
        fields {
            pub _signal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _delay: f32,
            pub _localizedAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LocalizedAudioClipSO>>>,
            pub _audioClipQueue: __il::Gc<crate::GlobalNamespace::AudioClipQueue>,
            pub _randomObjectPicker: __il::Gc<crate::GlobalNamespace::RandomObjectPicker_1<__il::Gc<crate::GlobalNamespace::LocalizedAudioClipSO>>>,
        }
        methods {
            inst fn Deinit();
            inst fn HandleGameEvent();
            inst fn Init(audioClipQueue: __il::Gc<crate::GlobalNamespace::AudioClipQueue>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
