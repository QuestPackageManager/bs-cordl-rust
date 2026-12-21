use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InstantiateParameters")]
cordl_type! {
    #[il2cpp("UnityEngine", "InstantiateParameters", feature = "UnityEngine+InstantiateParameters")]
    struct InstantiateParameters {
        fields {
            pub parent: __il::Gc<crate::UnityEngine::Transform>,
            pub scene: crate::UnityEngine::SceneManagement::Scene,
            pub worldSpace: bool,
            pub originalImmutable: bool,
        }
    }
}
