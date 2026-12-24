use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRController")]
cordl_type! {
    #[il2cpp("", "VRController", feature = "VRController")]
    class VRController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _node: crate::UnityEngine::XR::XRNode,
            pub _nodeIndex: i32,
            pub _viewAnchorTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _transformOffset: __il::Gc<crate::GlobalNamespace::VRControllerTransformOffset>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub anchorUpdateEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::VRController>, crate::UnityEngine::Pose>>,
            pub autoPlayActive: bool,
            pub _lastTrackedPosition: crate::UnityEngine::Vector3,
            pub _lastTrackedRotation: crate::UnityEngine::Quaternion,
            pub _poseFrame: i32,
            pub _poseValid: bool,
            pub _mouseMode: bool,
        }
        methods {
            static fn AdjustPose(originalPose: crate::UnityEngine::Pose, adjustment: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
            inst fn Init(vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>, xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>);
            static fn InvertControllerPose(finalPose: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SetupVRPlatformHelper();
            inst fn TryGetControllerOffset_ByRefMut0(poseOffset: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool = "TryGetControllerOffset";
            static fn TryGetControllerOffset_IVRPlatformHelper_VRControllerTransformOffset_XRNode_ByRefMut1(vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>, transformOffset: __il::Gc<crate::GlobalNamespace::VRControllerTransformOffset>, node: crate::UnityEngine::XR::XRNode, poseOffset: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool = "TryGetControllerOffset";
            inst fn Update();
            inst fn UpdateAnchorOffsetPose_1() = "UpdateAnchorOffsetPose";
            inst fn UpdateAnchorOffsetPose_Pose0(poseOffset: crate::UnityEngine::Pose) = "UpdateAnchorOffsetPose";
            static fn UpdatePoseOffset(node: __il::ByRef<crate::UnityEngine::XR::XRNode>, customPositionOffset: __il::ByRef<crate::UnityEngine::Vector3>, customRotationOffset: __il::ByRef<crate::UnityEngine::Vector3>, poseOffset: __il::ByRefMut<crate::UnityEngine::Pose>);
            inst fn _ctor() = ".ctor";
            inst fn add_anchorUpdateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::VRController>, crate::UnityEngine::Pose>>);
            inst fn get_active() -> bool;
            inst fn get_forward() -> crate::UnityEngine::Vector3;
            inst fn get_mouseMode() -> bool;
            inst fn get_node() -> crate::UnityEngine::XR::XRNode;
            inst fn get_nodeIndex() -> i32;
            inst fn get_poseFrame() -> i32;
            inst fn get_poseValid() -> bool;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_thumbstick() -> crate::UnityEngine::Vector2;
            inst fn get_triggerValue() -> f32;
            inst fn get_viewAnchorTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn remove_anchorUpdateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::VRController>, crate::UnityEngine::Pose>>);
            inst fn set_mouseMode(value: bool);
            inst fn set_node(value: crate::UnityEngine::XR::XRNode);
            inst fn set_nodeIndex(value: i32);
        }
    }
}
