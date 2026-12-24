use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRCameraRig")]
cordl_type! {
    #[il2cpp("", "OVRCameraRig", feature = "OVRCameraRig")]
    class OVRCameraRig: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _trackingSpace_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftEyeAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _centerEyeAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightEyeAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftHandAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightHandAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftHandAnchorDetached_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightHandAnchorDetached_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftControllerInHandAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftHandOnControllerAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightControllerInHandAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightHandOnControllerAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftControllerAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightControllerAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _trackerAnchor_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub UpdatedAnchors: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::OVRCameraRig>>>,
            pub TrackingSpaceChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Transform>>>,
            pub usePerEyeCameras: bool,
            pub useFixedUpdateForTracking: bool,
            pub disableEyeAnchorCameras: bool,
            pub _skipUpdate: bool,
            pub trackingSpaceName: __il::Gc<__il::Il2CppString>,
            pub trackerAnchorName: __il::Gc<__il::Il2CppString>,
            pub leftEyeAnchorName: __il::Gc<__il::Il2CppString>,
            pub centerEyeAnchorName: __il::Gc<__il::Il2CppString>,
            pub rightEyeAnchorName: __il::Gc<__il::Il2CppString>,
            pub leftHandAnchorName: __il::Gc<__il::Il2CppString>,
            pub rightHandAnchorName: __il::Gc<__il::Il2CppString>,
            pub leftControllerAnchorName: __il::Gc<__il::Il2CppString>,
            pub rightControllerAnchorName: __il::Gc<__il::Il2CppString>,
            pub leftHandAnchorDetachedName: __il::Gc<__il::Il2CppString>,
            pub rightHandAnchorDetachedName: __il::Gc<__il::Il2CppString>,
            pub leftControllerInHandAnchorName: __il::Gc<__il::Il2CppString>,
            pub leftHandOnControllerAnchorName: __il::Gc<__il::Il2CppString>,
            pub rightControllerInHandAnchorName: __il::Gc<__il::Il2CppString>,
            pub rightHandOnControllerAnchorName: __il::Gc<__il::Il2CppString>,
            pub _centerEyeCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _leftEyeCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _rightEyeCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _previousTrackingSpaceTransform: crate::UnityEngine::Matrix4x4,
        }
        methods {
            virtual(4) fn Awake();
            inst fn CheckForAnchorsInParent();
            virtual(11) fn CheckForTrackingSpaceChangesAndRaiseEvent();
            virtual(15) fn ComputeTrackReferenceMatrix() -> crate::UnityEngine::Matrix4x4;
            virtual(14) fn ConfigureAnchor(root: __il::Gc<crate::UnityEngine::Transform>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Transform>;
            virtual(13) fn EnsureGameObjectIntegrity();
            virtual(6) fn FixedUpdate();
            ctor fn New();
            virtual(10) fn OnBeforeRenderCallback();
            virtual(8) fn OnDestroy();
            virtual(12) fn RaiseUpdatedAnchorsEvent();
            virtual(5) fn Start();
            virtual(7) fn Update();
            virtual(9) fn UpdateAnchors(updateEyeAnchors: bool, updateHandAnchors: bool);
            inst fn _CheckForAnchorsInParent_g__Check_105_0<T>(node: __il::Gc<crate::UnityEngine::Transform>) = "<CheckForAnchorsInParent>g__Check|105_0";
            inst fn _ctor() = ".ctor";
            inst fn add_TrackingSpaceChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Transform>>>);
            inst fn add_UpdatedAnchors(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::OVRCameraRig>>>);
            inst fn get_centerEyeAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_leftControllerAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_leftControllerInHandAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_leftEyeAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_leftEyeCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_leftHandAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_leftHandAnchorDetached() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_leftHandOnControllerAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_rightControllerAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_rightControllerInHandAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_rightEyeAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_rightEyeCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_rightHandAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_rightHandAnchorDetached() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_rightHandOnControllerAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_trackerAnchor() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_trackingSpace() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn remove_TrackingSpaceChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Transform>>>);
            inst fn remove_UpdatedAnchors(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::OVRCameraRig>>>);
            inst fn set_centerEyeAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_leftControllerAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_leftControllerInHandAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_leftEyeAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_leftHandAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_leftHandAnchorDetached(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_leftHandOnControllerAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_rightControllerAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_rightControllerInHandAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_rightEyeAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_rightHandAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_rightHandAnchorDetached(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_rightHandOnControllerAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_trackerAnchor(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_trackingSpace(value: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
