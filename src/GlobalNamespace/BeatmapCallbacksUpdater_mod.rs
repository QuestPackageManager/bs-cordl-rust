use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCallbacksUpdater")]
cordl_type! {
    #[il2cpp("", "BeatmapCallbacksUpdater", feature = "BeatmapCallbacksUpdater")]
    class BeatmapCallbacksUpdater: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _prevSongTime: f32,
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn Pause();
            inst fn Resume();
            inst fn _ctor() = ".ctor";
        }
    }
}
