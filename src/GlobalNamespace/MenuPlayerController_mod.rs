use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuPlayerController")]
cordl_type! {
    #[il2cpp("", "MenuPlayerController", feature = "MenuPlayerController")]
    class MenuPlayerController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _leftController: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _rightController: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _headTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_headPos() -> crate::UnityEngine::Vector3;
            inst fn get_headRot() -> crate::UnityEngine::Quaternion;
            inst fn get_leftController() -> __il::Gc<crate::GlobalNamespace::VRController>;
            inst fn get_rightController() -> __il::Gc<crate::GlobalNamespace::VRController>;
        }
    }
}
