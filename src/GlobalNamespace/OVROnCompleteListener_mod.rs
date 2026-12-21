use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVROnCompleteListener")]
cordl_type! {
    #[il2cpp("", "OVROnCompleteListener", feature = "OVROnCompleteListener")]
    class OVROnCompleteListener: crate::UnityEngine::AndroidJavaProxy {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(11) fn onFailure();
            virtual(10) fn onSuccess();
        }
    }
}
