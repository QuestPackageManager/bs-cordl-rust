use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialNoteController")]
cordl_type! {
    #[il2cpp("", "TutorialNoteController", feature = "TutorialNoteController")]
    class TutorialNoteController: crate::GlobalNamespace::NoteController, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IGameNoteMirrorable,
            crate::GlobalNamespace::INoteMirrorable,
        }
        fields {
            pub _cuttableBySaberCore: __il::Gc<crate::GlobalNamespace::BoxCuttableBySaber>,
            pub _cuttableBySaberBeforeNote: __il::Gc<crate::GlobalNamespace::BoxCuttableBySaber>,
            pub _wrapperGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _beforeNoteCutWasOk: bool,
            pub _cutAngleTolerance: f32,
        }
        types {
            #[cfg(feature = "TutorialNoteController+Pool")]
            pub Pool = crate::GlobalNamespace::TutorialNoteController_Pool;
        }
        methods {
            virtual(14) fn Awake();
            inst fn HandleBeforeNoteWasCutBySaber(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            inst fn HandleCoreWasCutBySaber(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            virtual(22) fn HiddenStateDidChange(hide: bool);
            inst fn Init(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, cutAngleTolerance: f32, uniformScale: f32);
            ctor fn New();
            virtual(20) fn NoteDidPassMissedMarker();
            virtual(15) fn OnDestroy();
            virtual(23) fn Pause(pause: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_gameplayType() -> crate::GlobalNamespace::NoteData_GameplayType;
            inst fn get_noteMovement() -> __il::Gc<crate::GlobalNamespace::NoteMovement>;
            inst fn get_noteVisualModifierType() -> crate::GlobalNamespace::NoteVisualModifierType;
        }
    }
}
#[cfg(feature = "cordl_class_TutorialNoteController+Pool")]
cordl_type! {
    #[il2cpp("", "TutorialNoteController/Pool", feature = "TutorialNoteController+Pool")]
    class TutorialNoteController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::TutorialNoteController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
