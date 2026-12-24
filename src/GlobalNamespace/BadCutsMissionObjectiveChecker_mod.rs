use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BadCutsMissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "BadCutsMissionObjectiveChecker", feature = "BadCutsMissionObjectiveChecker")]
    class BadCutsMissionObjectiveChecker: crate::GlobalNamespace::SimpleValueMissionObjectiveChecker, marker = UnityObject {
        fields {
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
        }
        methods {
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            virtual(4) fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
