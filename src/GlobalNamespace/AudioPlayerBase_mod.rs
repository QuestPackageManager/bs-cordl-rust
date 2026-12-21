use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioPlayerBase")]
cordl_type! {
    #[il2cpp("", "AudioPlayerBase", feature = "AudioPlayerBase")]
    class AudioPlayerBase: crate::UnityEngine::MonoBehaviour {
        methods {
            virtual(5) fn FadeOut(duration: f32);
            ctor fn New();
            virtual(6) fn PauseCurrentChannel();
            virtual(7) fn UnPauseCurrentChannel();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_activeAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
        }
    }
}
