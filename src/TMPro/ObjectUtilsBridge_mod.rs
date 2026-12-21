use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+ObjectUtilsBridge")]
cordl_type! {
    #[il2cpp("TMPro", "ObjectUtilsBridge", feature = "TMPro+ObjectUtilsBridge")]
    class ObjectUtilsBridge: __il::Il2CppObject {
        methods {
            static fn MarkDirty(obj: __il::Gc<crate::UnityEngine::Object>);
        }
    }
}
