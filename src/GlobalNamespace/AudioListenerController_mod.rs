use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioListenerController")]
cordl_type! {
    #[il2cpp("", "AudioListenerController", feature = "AudioListenerController")]
    class AudioListenerController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _startAudioListenerPauseState: bool,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Pause();
            inst fn Resume();
            inst fn _ctor() = ".ctor";
            inst fn get_isPaused() -> bool;
        }
    }
}
