use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioTypeHelper")]
cordl_type! {
    #[il2cpp("", "AudioTypeHelper", feature = "AudioTypeHelper")]
    class AudioTypeHelper: __il::Il2CppObject {
        methods {
            static fn GetAudioTypeFromPath(path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::AudioType;
        }
    }
}
