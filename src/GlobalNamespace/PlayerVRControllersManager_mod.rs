use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerVRControllersManager")]
cordl_type! {
    #[il2cpp("", "PlayerVRControllersManager", feature = "PlayerVRControllersManager")]
    class PlayerVRControllersManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _leftHandVRController: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _rightHandVRController: __il::Gc<crate::GlobalNamespace::VRController>,
        }
        methods {
            inst fn DisableAutoplayForAllControllers();
            ctor fn New();
            inst fn SetupAutoplayForAllControllers();
            inst fn _ctor() = ".ctor";
            inst fn get_leftHandVRController() -> __il::Gc<crate::GlobalNamespace::VRController>;
            inst fn get_rightHandVRController() -> __il::Gc<crate::GlobalNamespace::VRController>;
        }
    }
}
