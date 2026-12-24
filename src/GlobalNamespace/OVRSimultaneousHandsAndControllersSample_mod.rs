use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimultaneousHandsAndControllersSample")]
cordl_type! {
    #[il2cpp("", "OVRSimultaneousHandsAndControllersSample", feature = "OVRSimultaneousHandsAndControllersSample")]
    class OVRSimultaneousHandsAndControllersSample: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub enableButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub disableButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub displayText: __il::Gc<crate::UnityEngine::UI::Text>,
        }
        methods {
            inst fn DisableSimultaneousHandsAndControllers();
            inst fn EnableSimultaneousHandsAndControllers();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
