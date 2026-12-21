use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+XRNodeState")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRNodeState", feature = "UnityEngine+XR+XRNodeState")]
    struct XRNodeState {
        fields {
            pub m_Type: crate::UnityEngine::XR::XRNode,
            pub m_AvailableFields: crate::UnityEngine::XR::AvailableTrackingData,
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_Rotation: crate::UnityEngine::Quaternion,
            pub m_Velocity: crate::UnityEngine::Vector3,
            pub m_AngularVelocity: crate::UnityEngine::Vector3,
            pub m_Acceleration: crate::UnityEngine::Vector3,
            pub m_AngularAcceleration: crate::UnityEngine::Vector3,
            pub m_Tracked: i32,
            pub m_UniqueID: u64,
        }
        methods {
            inst fn TryGetAcceleration(acceleration: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn TryGetAngularAcceleration(angularAcceleration: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn TryGetAngularVelocity(angularVelocity: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn TryGetPosition(position: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn TryGetRotation(rotation: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool;
            inst fn TryGetVelocity(velocity: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn TryGet_Quaternion1(inValue: crate::UnityEngine::Quaternion, availabilityFlag: crate::UnityEngine::XR::AvailableTrackingData, outValue: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool = "TryGet";
            inst fn TryGet_Vector3_0(inValue: crate::UnityEngine::Vector3, availabilityFlag: crate::UnityEngine::XR::AvailableTrackingData, outValue: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool = "TryGet";
            inst fn get_nodeType() -> crate::UnityEngine::XR::XRNode;
            inst fn set_nodeType(value: crate::UnityEngine::XR::XRNode);
            inst fn set_tracked(value: bool);
            inst fn set_uniqueID(value: u64);
        }
    }
}
