use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMicrogestureEventSource")]
cordl_type! {
    #[il2cpp("", "OVRMicrogestureEventSource", feature = "OVRMicrogestureEventSource")]
    class OVRMicrogestureEventSource: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _hand: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub GestureRecognizedEvent: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<crate::GlobalNamespace::OVRHand_MicrogestureType>>,
        }
        methods {
            inst fn CheckForNewGesture(gesture: crate::GlobalNamespace::OVRHand_MicrogestureType);
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_Hand() -> __il::Gc<crate::GlobalNamespace::OVRHand>;
            inst fn set_Hand(value: __il::Gc<crate::GlobalNamespace::OVRHand>);
        }
    }
}
