use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderSpawnData")]
cordl_type! {
    #[il2cpp("", "SliderSpawnData", feature = "SliderSpawnData")]
    struct SliderSpawnData {
        fields {
            pub headNoteOffset: crate::UnityEngine::Vector3,
            pub headGravityBase: f32,
            pub tailNoteOffset: crate::UnityEngine::Vector3,
            pub tailGravityBase: f32,
        }
        methods {
            inst fn _ctor(headNoteOffset: crate::UnityEngine::Vector3, headGravityBase: f32, tailNoteOffset: crate::UnityEngine::Vector3, tailGravityBase: f32) = ".ctor";
        }
    }
}
