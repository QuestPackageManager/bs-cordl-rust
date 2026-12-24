use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerGameNoteController")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerGameNoteController", feature = "MultiplayerConnectedPlayerGameNoteController")]
    class MultiplayerConnectedPlayerGameNoteController: crate::GlobalNamespace::MultiplayerConnectedPlayerNoteController, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ICubeNoteControllerInitializable_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>>,
            crate::GlobalNamespace::INoteMovementProvider,
            crate::GlobalNamespace::INoteVisualModifierTypeProvider,
        }
        fields {
            pub cubeNoteControllerDidInitEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>>>,
            pub _noteVisualModifierType: crate::GlobalNamespace::NoteVisualModifierType,
            pub _gameplayType: crate::GlobalNamespace::NoteData_GameplayType,
        }
        types {
            #[cfg(feature = "MultiplayerConnectedPlayerGameNoteController+Pool")]
            pub Pool = crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController_Pool;
        }
        methods {
            inst fn Init(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, noteVisualModifierType: crate::GlobalNamespace::NoteVisualModifierType, uniformScale: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_cubeNoteControllerDidInitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>>>);
            inst fn get_gameplayType() -> crate::GlobalNamespace::NoteData_GameplayType;
            inst fn get_noteMovement() -> __il::Gc<crate::GlobalNamespace::NoteMovement>;
            inst fn get_noteVisualModifierType() -> crate::GlobalNamespace::NoteVisualModifierType;
            inst fn remove_cubeNoteControllerDidInitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>>>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerGameNoteController+Pool")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerGameNoteController/Pool", feature = "MultiplayerConnectedPlayerGameNoteController+Pool")]
    class MultiplayerConnectedPlayerGameNoteController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
