use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FixedJoint")]
cordl_type! {
    #[il2cpp("UnityEngine", "FixedJoint", feature = "UnityEngine+FixedJoint")]
    class FixedJoint: crate::UnityEngine::Joint, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
