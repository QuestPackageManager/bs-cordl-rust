use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+SceneInstance")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "SceneInstance", feature = "UnityEngine+ResourceManagement+ResourceProviders+SceneInstance")]
    struct SceneInstance {
        fields {
            pub m_Scene: crate::UnityEngine::SceneManagement::Scene,
            pub m_ReleaseOnSceneUnloaded: bool,
            pub m_Operation: __il::Gc<crate::UnityEngine::AsyncOperation>,
        }
        methods {
            inst fn ActivateAsync() -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_ReleaseSceneOnSceneUnloaded() -> bool;
            inst fn get_Scene() -> crate::UnityEngine::SceneManagement::Scene;
            inst fn set_ReleaseSceneOnSceneUnloaded(value: bool);
            inst fn set_Scene(value: crate::UnityEngine::SceneManagement::Scene);
        }
    }
}
