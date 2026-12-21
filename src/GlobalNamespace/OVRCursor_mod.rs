use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRCursor")]
cordl_type! {
    #[il2cpp("", "OVRCursor", feature = "OVRCursor")]
    class OVRCursor: crate::UnityEngine::MonoBehaviour {
        methods {
            ctor fn New();
            virtual(4) fn SetCursorRay(ray: __il::Gc<crate::UnityEngine::Transform>);
            virtual(5) fn SetCursorStartDest(start: crate::UnityEngine::Vector3, dest: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
        }
    }
}
