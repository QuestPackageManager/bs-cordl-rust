use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SceneExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SceneExtensions", feature = "UnityEngine+Rendering+SceneExtensions")]
    class SceneExtensions: __il::Il2CppObject {
        methods {
            static fn GetGUID(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
