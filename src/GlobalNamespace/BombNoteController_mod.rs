use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BombNoteController")]
cordl_type! {
    #[il2cpp("", "BombNoteController", feature = "BombNoteController")]
    class BombNoteController: crate::GlobalNamespace::NoteController, marker = UnityObject {
        fields {
            pub _cuttableBySaber: __il::Gc<crate::GlobalNamespace::CuttableBySaber>,
            pub _wrapperGO: __il::Gc<crate::UnityEngine::GameObject>,
        }
        types {
            #[cfg(feature = "BombNoteController+Pool")]
            pub Pool = crate::GlobalNamespace::BombNoteController_Pool;
        }
        methods {
            virtual(14) fn Awake();
            inst fn HandleDidPassHalfJump();
            inst fn HandleWasCutBySaber(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            virtual(22) fn HiddenStateDidChange(hide: bool);
            inst fn Init(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>);
            ctor fn New();
            virtual(20) fn NoteDidPassMissedMarker();
            virtual(21) fn NoteDidStartDissolving();
            virtual(15) fn OnDestroy();
            virtual(23) fn Pause(pause: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BombNoteController+Pool")]
cordl_type! {
    #[il2cpp("", "BombNoteController/Pool", feature = "BombNoteController+Pool")]
    class BombNoteController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::BombNoteController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
