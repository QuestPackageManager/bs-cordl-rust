use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TagPropertyAttribute")]
cordl_type! {
    #[il2cpp("", "TagPropertyAttribute", feature = "TagPropertyAttribute")]
    class TagPropertyAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
