use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirroredGameNoteController")]
cordl_type! {
    #[il2cpp("", "MirroredGameNoteController", feature = "MirroredGameNoteController")]
    class MirroredGameNoteController: crate::GlobalNamespace::MirroredNoteController_1<__il::Gc<crate::GlobalNamespace::IGameNoteMirrorable>>, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ICubeNoteControllerInitializable_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>,
            crate::GlobalNamespace::INoteMovementProvider,
            crate::GlobalNamespace::INoteVisualModifierTypeProvider,
        }
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub cubeNoteControllerDidInitEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>>,
        }
        types {
            #[cfg(feature = "MirroredGameNoteController+Pool")]
            pub Pool = crate::GlobalNamespace::MirroredGameNoteController_Pool;
        }
        methods {
            virtual(10) fn Mirror(noteController: __il::Gc<crate::GlobalNamespace::IGameNoteMirrorable>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_cubeNoteControllerDidInitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>>);
            inst fn get_noteMovement() -> __il::Gc<crate::GlobalNamespace::NoteMovement>;
            inst fn get_noteVisualModifierType() -> crate::GlobalNamespace::NoteVisualModifierType;
            inst fn remove_cubeNoteControllerDidInitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>>);
        }
    }
}
#[cfg(feature = "cordl_class_MirroredGameNoteController+Pool")]
cordl_type! {
    #[il2cpp("", "MirroredGameNoteController/Pool", feature = "MirroredGameNoteController+Pool")]
    class MirroredGameNoteController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
