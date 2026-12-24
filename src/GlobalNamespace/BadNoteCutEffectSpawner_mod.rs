use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BadNoteCutEffectSpawner")]
cordl_type! {
    #[il2cpp("", "BadNoteCutEffectSpawner", feature = "BadNoteCutEffectSpawner")]
    class BadNoteCutEffectSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _failFlyingSpriteSpawner: __il::Gc<crate::GlobalNamespace::FlyingSpriteSpawner>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _initData: __il::Gc<crate::GlobalNamespace::CoreGameHUDController_InitData>,
        }
        methods {
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
