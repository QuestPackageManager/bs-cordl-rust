use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainCamera")]
cordl_type! {
    #[il2cpp("", "MainCamera", feature = "MainCamera")]
    class MainCamera: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_camera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn set_enableCamera(value: bool);
        }
    }
}
