use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+Controller")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "Controller", feature = "BeatSaber+GameSettings+Controller")]
    struct Controller {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub rotation: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn HasDefaultValues() -> bool;
        }
    }
}
