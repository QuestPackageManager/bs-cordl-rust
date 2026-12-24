use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RenderTextureFromPostEffect")]
cordl_type! {
    #[il2cpp("", "RenderTextureFromPostEffect", feature = "RenderTextureFromPostEffect")]
    class RenderTextureFromPostEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _targetTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnRenderImage(src: __il::Gc<crate::UnityEngine::RenderTexture>, dst: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn _ctor() = ".ctor";
            inst fn get_targetTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
        }
    }
}
