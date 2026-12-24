use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BurstSliderGameNoteController")]
cordl_type! {
    #[il2cpp("", "BurstSliderGameNoteController", feature = "BurstSliderGameNoteController")]
    class BurstSliderGameNoteController: crate::GlobalNamespace::NoteController, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ICubeNoteControllerInitializable_1<__il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>>,
            crate::GlobalNamespace::IGameNoteMirrorable,
            crate::GlobalNamespace::INoteMirrorable,
            crate::GlobalNamespace::INoteMovementProvider,
            crate::GlobalNamespace::INoteVisualModifierTypeProvider,
        }
        fields {
            pub _bigCuttableBySaberList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BoxCuttableBySaber>>>,
            pub _smallCuttableBySaberList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BoxCuttableBySaber>>>,
            pub _wrapperGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub cubeNoteControllerDidInitEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>>>,
            pub _noteVisualModifierType: crate::GlobalNamespace::NoteVisualModifierType,
            pub _gameplayType: crate::GlobalNamespace::NoteData_GameplayType,
            pub _bigCuttableBySaber: __il::Gc<crate::GlobalNamespace::BoxCuttableBySaber>,
            pub _originalColliderSize: crate::UnityEngine::Vector3,
            pub _originalColliderCenter: crate::UnityEngine::Vector3,
            pub _moveEndOffsetZ: f32,
            pub _jumpEndOffsetZ: f32,
        }
        types {
            #[cfg(feature = "BurstSliderGameNoteController+Pool")]
            pub Pool = crate::GlobalNamespace::BurstSliderGameNoteController_Pool;
        }
        methods {
            virtual(14) fn Awake();
            inst fn HandleBigWasCutBySaber(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            inst fn HandleCut(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3, allowBadCut: bool);
            inst fn HandleSmallWasCutBySaber(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            virtual(22) fn HiddenStateDidChange(hide: bool);
            inst fn Init(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, noteVisualModifierType: crate::GlobalNamespace::NoteVisualModifierType, uniformScale: f32);
            virtual(16) fn ManualUpdate();
            ctor fn New();
            virtual(20) fn NoteDidPassMissedMarker();
            virtual(21) fn NoteDidStartDissolving();
            virtual(17) fn NoteDidStartJump();
            virtual(15) fn OnDestroy();
            virtual(23) fn Pause(pause: bool);
            inst fn SetBigCuttableColliderSize();
            inst fn _ctor() = ".ctor";
            inst fn add_cubeNoteControllerDidInitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>>>);
            inst fn get_gameplayType() -> crate::GlobalNamespace::NoteData_GameplayType;
            inst fn get_noteMovement() -> __il::Gc<crate::GlobalNamespace::NoteMovement>;
            inst fn get_noteVisualModifierType() -> crate::GlobalNamespace::NoteVisualModifierType;
            inst fn remove_cubeNoteControllerDidInitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>>>);
        }
    }
}
#[cfg(feature = "cordl_class_BurstSliderGameNoteController+Pool")]
cordl_type! {
    #[il2cpp("", "BurstSliderGameNoteController/Pool", feature = "BurstSliderGameNoteController+Pool")]
    class BurstSliderGameNoteController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
