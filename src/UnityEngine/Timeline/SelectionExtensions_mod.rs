use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+SelectionExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "SelectionExtensions", feature = "UnityEngine+Timeline+SelectionExtensions")]
    class SelectionExtensions: __il::Il2CppObject {
        methods {
            static fn GetObjectId(obj: __il::Gc<crate::UnityEngine::Object>) -> crate::UnityEngine::Timeline::ObjectId;
        }
    }
}
