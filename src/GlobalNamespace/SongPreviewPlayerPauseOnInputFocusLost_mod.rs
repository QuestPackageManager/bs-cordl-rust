use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPreviewPlayerPauseOnInputFocusLost")]
cordl_type! {
    #[il2cpp("", "SongPreviewPlayerPauseOnInputFocusLost", feature = "SongPreviewPlayerPauseOnInputFocusLost")]
    class SongPreviewPlayerPauseOnInputFocusLost: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::AudioPlayerBase>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
        }
        methods {
            inst fn HandleInputFocusCaptured();
            inst fn HandleInputFocusReleased();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
