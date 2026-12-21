use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+MultiplayerAvatarAudioController")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "MultiplayerAvatarAudioController", feature = "BeatSaber+AvatarCore+MultiplayerAvatarAudioController")]
    class MultiplayerAvatarAudioController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        methods {
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn set_connectedPlayer(value: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
        }
    }
}
