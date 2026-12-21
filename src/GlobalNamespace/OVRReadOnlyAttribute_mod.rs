use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRReadOnlyAttribute")]
cordl_type! {
    #[il2cpp("", "OVRReadOnlyAttribute", feature = "OVRReadOnlyAttribute")]
    class OVRReadOnlyAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
