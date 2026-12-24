use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioPlayerBase")]
cordl_type! {
    #[il2cpp("", "AudioPlayerBase", feature = "AudioPlayerBase")]
    class AudioPlayerBase: crate::UnityEngine::MonoBehaviour, contract = AudioPlayerBase_Methods, marker = UnityObject {
        methods {
            abstract(5) fn FadeOut(duration: f32);
            ctor fn New();
            abstract(6) fn PauseCurrentChannel();
            abstract(7) fn UnPauseCurrentChannel();
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_activeAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
        }
    }
}
