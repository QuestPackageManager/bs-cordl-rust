use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+DisallowMultipleComponent")]
cordl_type! {
    #[il2cpp("UnityEngine", "DisallowMultipleComponent", feature = "UnityEngine+DisallowMultipleComponent")]
    class DisallowMultipleComponent: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
