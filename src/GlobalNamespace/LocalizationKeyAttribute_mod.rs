use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalizationKeyAttribute")]
cordl_type! {
    #[il2cpp("", "LocalizationKeyAttribute", feature = "LocalizationKeyAttribute")]
    class LocalizationKeyAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
