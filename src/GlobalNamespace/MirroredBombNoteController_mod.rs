use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirroredBombNoteController")]
cordl_type! {
    #[il2cpp("", "MirroredBombNoteController", feature = "MirroredBombNoteController")]
    class MirroredBombNoteController: crate::GlobalNamespace::MirroredNoteController_1<__il::Gc<crate::GlobalNamespace::INoteMirrorable>>, marker = UnityObject {
        types {
            #[cfg(feature = "MirroredBombNoteController+Pool")]
            pub Pool = crate::GlobalNamespace::MirroredBombNoteController_Pool;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MirroredBombNoteController+Pool")]
cordl_type! {
    #[il2cpp("", "MirroredBombNoteController/Pool", feature = "MirroredBombNoteController+Pool")]
    class MirroredBombNoteController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MirroredBombNoteController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
