use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialNoteCutEffectSpawner")]
cordl_type! {
    #[il2cpp("", "TutorialNoteCutEffectSpawner", feature = "TutorialNoteCutEffectSpawner")]
    class TutorialNoteCutEffectSpawner: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _failFlyingTextSpawner: __il::Gc<crate::GlobalNamespace::FlyingTextSpawner>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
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
