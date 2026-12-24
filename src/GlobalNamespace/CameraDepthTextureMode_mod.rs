use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CameraDepthTextureMode")]
cordl_type! {
    #[il2cpp("", "CameraDepthTextureMode", feature = "CameraDepthTextureMode")]
    class CameraDepthTextureMode: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _depthTextureMode: crate::UnityEngine::DepthTextureMode,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
