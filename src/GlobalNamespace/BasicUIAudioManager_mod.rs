use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BasicUIAudioManager")]
cordl_type! {
    #[il2cpp("", "BasicUIAudioManager", feature = "BasicUIAudioManager")]
    class BasicUIAudioManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _buttonClickEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::Signal>>>,
            pub _audioSources: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioSource>>>,
            pub _clickSounds: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _minPitch: f32,
            pub _maxPitch: f32,
            pub _index: i32,
            pub _randomSoundPicker: __il::Gc<crate::GlobalNamespace::RandomObjectPicker_1<__il::Gc<crate::UnityEngine::AudioClip>>>,
        }
        methods {
            inst fn HandleButtonClickEvent();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
