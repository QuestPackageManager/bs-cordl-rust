use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+InputTracking")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "InputTracking", feature = "UnityEngine+XR+InputTracking")]
    class InputTracking: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+XR+InputTracking+TrackingStateEventType")]
            pub TrackingStateEventType = crate::UnityEngine::XR::InputTracking_TrackingStateEventType;
        }
        methods {
            static fn GetDeviceIdAtXRNode(node: crate::UnityEngine::XR::XRNode) -> u64;
            static fn GetNodeStates(nodeStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::XRNodeState>>);
            static fn GetNodeStates_Internal(nodeStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::XRNodeState>>);
            static fn GetNodeStates_Internal_Injected(nodeStates: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>);
            static fn InvokeTrackingEvent(eventType: crate::UnityEngine::XR::InputTracking_TrackingStateEventType, nodeType: crate::UnityEngine::XR::XRNode, uniqueID: i64, tracked: bool);
            static fn add_nodeAdded(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::XR::XRNodeState>>);
            static fn add_nodeRemoved(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::XR::XRNodeState>>);
            static fn remove_nodeAdded(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::XR::XRNodeState>>);
            static fn remove_nodeRemoved(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::XR::XRNodeState>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+InputTracking+TrackingStateEventType")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "InputTracking/TrackingStateEventType")]
    enum InputTracking_TrackingStateEventType: i32 {
        NodeAdded = 0i32,
        NodeRemoved = 1i32,
        TrackingAcquired = 2i32,
        TrackingLost = 3i32,
    }
}
