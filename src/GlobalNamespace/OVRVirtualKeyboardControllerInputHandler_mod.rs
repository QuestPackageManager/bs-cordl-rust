use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRVirtualKeyboardControllerInputHandler")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboardControllerInputHandler", feature = "OVRVirtualKeyboardControllerInputHandler")]
    class OVRVirtualKeyboardControllerInputHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
