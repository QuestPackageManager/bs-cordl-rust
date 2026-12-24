use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGrabbable")]
cordl_type! {
    #[il2cpp("", "OVRGrabbable", feature = "OVRGrabbable")]
    class OVRGrabbable: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_allowOffhandGrab: bool,
            pub m_snapPosition: bool,
            pub m_snapOrientation: bool,
            pub m_snapOffset: __il::Gc<crate::UnityEngine::Transform>,
            pub m_grabPoints: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Collider>>>,
            pub m_grabbedKinematic: bool,
            pub m_grabbedCollider: __il::Gc<crate::UnityEngine::Collider>,
            pub m_grabbedBy: __il::Gc<crate::GlobalNamespace::OVRGrabber>,
        }
        methods {
            inst fn Awake();
            virtual(4) fn GrabBegin(hand: __il::Gc<crate::GlobalNamespace::OVRGrabber>, grabPoint: __il::Gc<crate::UnityEngine::Collider>);
            virtual(5) fn GrabEnd(linearVelocity: crate::UnityEngine::Vector3, angularVelocity: crate::UnityEngine::Vector3);
            ctor fn New();
            inst fn OnDestroy();
            virtual(6) fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_allowOffhandGrab() -> bool;
            inst fn get_grabPoints() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Collider>>>;
            inst fn get_grabbedBy() -> __il::Gc<crate::GlobalNamespace::OVRGrabber>;
            inst fn get_grabbedRigidbody() -> __il::Gc<crate::UnityEngine::Rigidbody>;
            inst fn get_grabbedTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_isGrabbed() -> bool;
            inst fn get_snapOffset() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_snapOrientation() -> bool;
            inst fn get_snapPosition() -> bool;
        }
    }
}
