use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRNodeStateProperties")]
cordl_type! {
    #[il2cpp("", "OVRNodeStateProperties", feature = "OVRNodeStateProperties")]
    class OVRNodeStateProperties: __il::Il2CppObject {
        methods {
            static fn GetNodeStatePropertyQuaternion(nodeType: crate::UnityEngine::XR::XRNode, propertyType: crate::GlobalNamespace::NodeStatePropertyType, ovrpNodeType: crate::GlobalNamespace::OVRPlugin_Node, stepType: crate::GlobalNamespace::OVRPlugin_Step, retQuat: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool;
            static fn GetNodeStatePropertyVector3(nodeType: crate::UnityEngine::XR::XRNode, propertyType: crate::GlobalNamespace::NodeStatePropertyType, ovrpNodeType: crate::GlobalNamespace::OVRPlugin_Node, stepType: crate::GlobalNamespace::OVRPlugin_Step, retVec: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn GetUnityXRNodeStateQuaternion(nodeType: crate::UnityEngine::XR::XRNode, propertyType: crate::GlobalNamespace::NodeStatePropertyType, retQuat: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool;
            static fn GetUnityXRNodeStateVector3(nodeType: crate::UnityEngine::XR::XRNode, propertyType: crate::GlobalNamespace::NodeStatePropertyType, retVec: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn IsHmdPresent() -> bool;
            static fn ValidateProperty(nodeType: crate::UnityEngine::XR::XRNode, requestedNodeState: __il::ByRefMut<crate::UnityEngine::XR::XRNodeState>) -> bool;
        }
    }
}
