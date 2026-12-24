use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RandomNoteRotation")]
cordl_type! {
    #[il2cpp("", "RandomNoteRotation", feature = "RandomNoteRotation")]
    class RandomNoteRotation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INoteControllerDidInitEvent,
        }
        fields {
            pub _noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn Awake();
            inst fn HandleNoteControllerDidInit(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
