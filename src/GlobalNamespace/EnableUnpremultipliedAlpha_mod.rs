use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnableUnpremultipliedAlpha")]
cordl_type! {
    #[il2cpp("", "EnableUnpremultipliedAlpha", feature = "EnableUnpremultipliedAlpha")]
    class EnableUnpremultipliedAlpha: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
