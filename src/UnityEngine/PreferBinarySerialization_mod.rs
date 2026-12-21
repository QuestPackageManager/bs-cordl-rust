use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PreferBinarySerialization")]
cordl_type! {
    #[il2cpp("UnityEngine", "PreferBinarySerialization", feature = "UnityEngine+PreferBinarySerialization")]
    class PreferBinarySerialization: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
