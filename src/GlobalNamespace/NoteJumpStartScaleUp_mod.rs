use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteJumpStartScaleUp")]
cordl_type! {
    #[il2cpp("", "NoteJumpStartScaleUp", feature = "NoteJumpStartScaleUp")]
    class NoteJumpStartScaleUp: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INoteControllerDidInitEvent,
        }
        fields {
            pub _fullScaleJumpPart: f32,
            pub _targetTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _noteController: __il::Gc<crate::GlobalNamespace::NoteController>,
            pub _noteJump: __il::Gc<crate::GlobalNamespace::NoteJump>,
        }
        methods {
            inst fn Awake();
            inst fn HandleNoteControllerDidInit(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            inst fn HandleNoteJumpDidUpdateProgress(progress: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn UpdateScale(progress: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
