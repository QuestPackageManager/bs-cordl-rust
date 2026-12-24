use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorNoteVisuals")]
cordl_type! {
    #[il2cpp("", "ColorNoteVisuals", feature = "ColorNoteVisuals")]
    class ColorNoteVisuals: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INoteControllerDidInitEvent,
            crate::GlobalNamespace::INoteControllerNoteDidPassJumpThreeQuartersEvent,
            crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent,
        }
        fields {
            pub _defaultColorAlpha: f32,
            pub _noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>,
            pub _materialPropertyBlockControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>>>,
            pub _arrowMeshRenderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MeshRenderer>>>,
            pub _circleMeshRenderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MeshRenderer>>>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub didInitEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ColorNoteVisuals>, __il::Gc<crate::GlobalNamespace::NoteControllerBase>>>,
            pub _noteColor: crate::UnityEngine::Color,
        }
        methods {
            inst fn Awake();
            inst fn HandleNoteControllerDidInit(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            inst fn HandleNoteControllerNoteDidPassJumpThreeQuarters(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            inst fn HandleNoteControllerNoteDidStartDissolving(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>, duration: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn add_didInitEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ColorNoteVisuals>, __il::Gc<crate::GlobalNamespace::NoteControllerBase>>>);
            inst fn remove_didInitEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ColorNoteVisuals>, __il::Gc<crate::GlobalNamespace::NoteControllerBase>>>);
            inst fn set_showArrow(value: bool);
            inst fn set_showCircle(value: bool);
        }
    }
}
