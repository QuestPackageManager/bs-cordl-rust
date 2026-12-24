use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVROnCompleteListener")]
cordl_type! {
    #[il2cpp("", "OVROnCompleteListener", feature = "OVROnCompleteListener")]
    class OVROnCompleteListener: crate::UnityEngine::AndroidJavaProxy, contract = OVROnCompleteListener_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(11) fn onFailure();
            abstract(10) fn onSuccess();
        }
    }
}
