use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerBombNoteController")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerBombNoteController", feature = "MultiplayerConnectedPlayerBombNoteController")]
    class MultiplayerConnectedPlayerBombNoteController: crate::GlobalNamespace::MultiplayerConnectedPlayerNoteController, marker = UnityObject {
        types {
            #[cfg(feature = "MultiplayerConnectedPlayerBombNoteController+Pool")]
            pub Pool = crate::GlobalNamespace::MultiplayerConnectedPlayerBombNoteController_Pool;
        }
        methods {
            inst fn Init(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerBombNoteController+Pool")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerBombNoteController/Pool", feature = "MultiplayerConnectedPlayerBombNoteController+Pool")]
    class MultiplayerConnectedPlayerBombNoteController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBombNoteController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
