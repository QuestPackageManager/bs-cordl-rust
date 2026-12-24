use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissMissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "MissMissionObjectiveChecker", feature = "MissMissionObjectiveChecker")]
    class MissMissionObjectiveChecker: crate::GlobalNamespace::SimpleValueMissionObjectiveChecker, marker = UnityObject {
        fields {
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
        }
        methods {
            inst fn HandleNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            virtual(4) fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
