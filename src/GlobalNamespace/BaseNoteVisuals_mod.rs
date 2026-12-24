use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BaseNoteVisuals")]
cordl_type! {
    #[il2cpp("", "BaseNoteVisuals", feature = "BaseNoteVisuals")]
    class BaseNoteVisuals: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INoteControllerDidInitEvent,
            crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent,
        }
        fields {
            pub _cutoutAnimateEffect: __il::Gc<crate::GlobalNamespace::CutoutAnimateEffect>,
            pub _noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>,
        }
        methods {
            inst fn AnimateCutout(cutoutStart: f32, cutoutEnd: f32, duration: f32);
            inst fn Awake();
            inst fn HandleNoteControllerDidInit(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            inst fn HandleNoteControllerNoteDidStartDissolving(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>, duration: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
