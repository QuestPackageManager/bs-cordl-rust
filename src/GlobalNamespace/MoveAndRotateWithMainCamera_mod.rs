use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MoveAndRotateWithMainCamera")]
cordl_type! {
    #[il2cpp("", "MoveAndRotateWithMainCamera", feature = "MoveAndRotateWithMainCamera")]
    class MoveAndRotateWithMainCamera: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _mainCamera: __il::Gc<crate::GlobalNamespace::MainCamera>,
            pub _rotationOffset: crate::UnityEngine::Quaternion,
            pub _positionOffset: crate::UnityEngine::Vector3,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnPreCullCallback(context: crate::UnityEngine::Rendering::ScriptableRenderContext, currentCamera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn _ctor() = ".ctor";
        }
    }
}
