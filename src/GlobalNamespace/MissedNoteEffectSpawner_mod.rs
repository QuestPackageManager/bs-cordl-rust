use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissedNoteEffectSpawner")]
cordl_type! {
    #[il2cpp("", "MissedNoteEffectSpawner", feature = "MissedNoteEffectSpawner")]
    class MissedNoteEffectSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missedNoteFlyingSpriteSpawner: __il::Gc<crate::GlobalNamespace::FlyingSpriteSpawner>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _initData: __il::Gc<crate::GlobalNamespace::CoreGameHUDController_InitData>,
            pub _spawnPosZ: f32,
        }
        methods {
            inst fn HandleNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
