use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteSpawnData")]
cordl_type! {
    #[il2cpp("", "NoteSpawnData", feature = "NoteSpawnData")]
    struct NoteSpawnData {
        fields {
            pub moveStartOffset: crate::UnityEngine::Vector3,
            pub moveEndOffset: crate::UnityEngine::Vector3,
            pub jumpEndOffset: crate::UnityEngine::Vector3,
            pub gravityBase: f32,
        }
        methods {
            inst fn _ctor(moveStartOffset: crate::UnityEngine::Vector3, moveEndOffset: crate::UnityEngine::Vector3, jumpEndOffset: crate::UnityEngine::Vector3, gravityBase: f32) = ".ctor";
        }
    }
}
