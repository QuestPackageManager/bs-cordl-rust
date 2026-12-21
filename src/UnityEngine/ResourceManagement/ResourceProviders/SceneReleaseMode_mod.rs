use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+SceneReleaseMode")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "SceneReleaseMode")]
    enum SceneReleaseMode: i32 {
        OnlyReleaseSceneOnHandleRelease = 1i32,
        ReleaseSceneWhenSceneUnloaded = 0i32,
    }
}
