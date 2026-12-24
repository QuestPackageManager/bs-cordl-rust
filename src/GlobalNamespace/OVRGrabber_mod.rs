use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGrabber")]
cordl_type! {
    #[il2cpp("", "OVRGrabber", feature = "OVRGrabber")]
    class OVRGrabber: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub grabBegin: f32,
            pub grabEnd: f32,
            pub m_parentHeldObject: bool,
            pub m_moveHandPosition: bool,
            pub m_gripTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub m_grabVolumes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Collider>>>,
            pub m_controller: crate::GlobalNamespace::OVRInput_Controller,
            pub m_parentTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub m_player: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_grabVolumeEnabled: bool,
            pub m_lastPos: crate::UnityEngine::Vector3,
            pub m_lastRot: crate::UnityEngine::Quaternion,
            pub m_anchorOffsetRotation: crate::UnityEngine::Quaternion,
            pub m_anchorOffsetPosition: crate::UnityEngine::Vector3,
            pub m_prevFlex: f32,
            pub m_grabbedObj: __il::Gc<crate::GlobalNamespace::OVRGrabbable>,
            pub m_grabbedObjectPosOff: crate::UnityEngine::Vector3,
            pub m_grabbedObjectRotOff: crate::UnityEngine::Quaternion,
            pub m_grabCandidates: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::OVRGrabbable>, i32>>,
            pub m_operatingWithoutOVRCameraRig: bool,
        }
        methods {
            virtual(4) fn Awake();
            inst fn CheckForGrabOrRelease(prevFlex: f32);
            inst fn ForceRelease(grabbable: __il::Gc<crate::GlobalNamespace::OVRGrabbable>);
            virtual(7) fn GrabBegin();
            inst fn GrabEnd();
            virtual(9) fn GrabVolumeEnable(enabled: bool);
            inst fn GrabbableRelease(linearVelocity: crate::UnityEngine::Vector3, angularVelocity: crate::UnityEngine::Vector3);
            virtual(8) fn MoveGrabbedObject(pos: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion, forceTeleport: bool);
            ctor fn New();
            virtual(10) fn OffhandGrabbed(grabbable: __il::Gc<crate::GlobalNamespace::OVRGrabbable>);
            inst fn OnDestroy();
            inst fn OnTriggerEnter(otherCollider: __il::Gc<crate::UnityEngine::Collider>);
            inst fn OnTriggerExit(otherCollider: __il::Gc<crate::UnityEngine::Collider>);
            inst fn OnUpdatedAnchors();
            inst fn SetPlayerIgnoreCollision(grabbable: __il::Gc<crate::UnityEngine::GameObject>, ignore: bool);
            virtual(5) fn Start();
            virtual(6) fn Update();
            inst fn _Awake_b__23_0(r: __il::Gc<crate::GlobalNamespace::OVRCameraRig>) = "<Awake>b__23_0";
            inst fn _ctor() = ".ctor";
            inst fn get_grabbedObject() -> __il::Gc<crate::GlobalNamespace::OVRGrabbable>;
        }
    }
}
