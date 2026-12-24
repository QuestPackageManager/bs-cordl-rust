use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleAudioPlayer")]
cordl_type! {
    #[il2cpp("", "SimpleAudioPlayer", feature = "SimpleAudioPlayer")]
    class SimpleAudioPlayer: crate::GlobalNamespace::AudioPlayerBase, marker = UnityObject {
        fields {
            pub _audioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _targetVolume: f32,
            pub _loop: bool,
            pub _fadeSpeed: f32,
            pub _fadingIn: bool,
        }
        methods {
            inst fn FadeIn(duration: f32);
            virtual(5) fn FadeOut(duration: f32);
            ctor fn New();
            virtual(6) fn PauseCurrentChannel();
            inst fn Start();
            virtual(7) fn UnPauseCurrentChannel();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_activeAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
        }
    }
}
