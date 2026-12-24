use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteDebrisSpawner")]
cordl_type! {
    #[il2cpp("", "NoteDebrisSpawner", feature = "NoteDebrisSpawner")]
    class NoteDebrisSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INoteDebrisDidFinishEvent,
        }
        fields {
            pub _rotation: f32,
            pub _cutDirMultiplier: f32,
            pub _fromCenterSpeed: f32,
            pub _moveSpeedMultiplier: f32,
            pub _normalNotesDebrisPool: __il::Gc<crate::GlobalNamespace::NoteDebris_Pool>,
            pub _burstSliderHeadNotesDebrisPool: __il::Gc<crate::GlobalNamespace::NoteDebris_Pool>,
            pub _burstSliderElementNotesDebrisPool: __il::Gc<crate::GlobalNamespace::NoteDebris_Pool>,
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
            pub _poolForNoteGameplayType: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::NoteData_GameplayType, __il::Gc<crate::GlobalNamespace::NoteDebris_Pool>>>,
            pub _poolForNoteDebris: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::NoteDebris>, __il::Gc<crate::GlobalNamespace::NoteDebris_Pool>>>,
        }
        consts {
            kLifeTimeOffset: f32 = 0.05f32;
            kMaxLifeTime: f32 = 2f32;
            kMinLifeTime: f32 = 0.2f32;
        }
        methods {
            inst fn DespawnNoteDebris(noteDebris: __il::Gc<crate::GlobalNamespace::NoteDebris>);
            inst fn HandleNoteDebrisDidFinish(noteDebris: __il::Gc<crate::GlobalNamespace::NoteDebris>);
            ctor fn New();
            inst fn SpawnDebris(noteGameplayType: crate::GlobalNamespace::NoteData_GameplayType, cutPoint: crate::UnityEngine::Vector3, cutNormal: crate::UnityEngine::Vector3, saberSpeed: f32, saberDir: crate::UnityEngine::Vector3, notePos: crate::UnityEngine::Vector3, noteRotation: crate::UnityEngine::Quaternion, noteScale: crate::UnityEngine::Vector3, colorType: crate::GlobalNamespace::ColorType, timeToNextColorNote: f32, moveVec: crate::UnityEngine::Vector3);
            inst fn SpawnNoteDebris(noteGameplayType: crate::GlobalNamespace::NoteData_GameplayType, debris0: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::NoteDebris>>, debris1: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::NoteDebris>>);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
