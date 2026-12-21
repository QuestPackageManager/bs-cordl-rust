use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrefabTemplate")]
cordl_type! {
    #[il2cpp("", "PrefabTemplate", feature = "PrefabTemplate")]
    class PrefabTemplate: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
