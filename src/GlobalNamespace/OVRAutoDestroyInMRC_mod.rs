use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRAutoDestroyInMRC")]
cordl_type! {
    #[il2cpp("", "OVRAutoDestroyInMRC", feature = "OVRAutoDestroyInMRC")]
    class OVRAutoDestroyInMRC: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
