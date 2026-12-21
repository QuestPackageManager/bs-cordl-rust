use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRLayerAttribute")]
cordl_type! {
    #[il2cpp("", "OVRLayerAttribute", feature = "OVRLayerAttribute")]
    class OVRLayerAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
