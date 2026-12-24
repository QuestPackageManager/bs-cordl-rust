use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SceneRenderPipeline")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SceneRenderPipeline", feature = "UnityEngine+Rendering+SceneRenderPipeline")]
    class SceneRenderPipeline: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
