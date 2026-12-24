use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRWaitCursor")]
cordl_type! {
    #[il2cpp("", "OVRWaitCursor", feature = "OVRWaitCursor")]
    class OVRWaitCursor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub rotateSpeeds: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
