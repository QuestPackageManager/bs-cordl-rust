use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPreviewPlayerPauseOnInputFocusLost")]
cordl_type! {
    #[il2cpp("", "SongPreviewPlayerPauseOnInputFocusLost", feature = "SongPreviewPlayerPauseOnInputFocusLost")]
    class SongPreviewPlayerPauseOnInputFocusLost: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::AudioPlayerBase>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
        }
        methods {
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
