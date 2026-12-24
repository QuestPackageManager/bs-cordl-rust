use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRVirtualKeyboardHandInputHandler")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboardHandInputHandler", feature = "OVRVirtualKeyboardHandInputHandler")]
    class OVRVirtualKeyboardHandInputHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
