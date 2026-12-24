use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ComboController")]
cordl_type! {
    #[il2cpp("", "ComboController", feature = "ComboController")]
    class ComboController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IComboController,
        }
        fields {
            pub _playerHeadAndObstacleInteraction: __il::Gc<crate::GlobalNamespace::PlayerHeadAndObstacleInteraction>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub comboDidChangeEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub comboBreakingEventHappenedEvent: __il::Gc<crate::System::Action>,
            pub _combo: i32,
            pub _maxCombo: i32,
        }
        methods {
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn HandleNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandlePlayerHeadDidEnterObstacles();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_comboBreakingEventHappenedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_comboDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn get_maxCombo() -> i32;
            inst fn remove_comboBreakingEventHappenedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_comboDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
