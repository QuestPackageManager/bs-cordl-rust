use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HideInInspector")]
cordl_type! {
    #[il2cpp("UnityEngine", "HideInInspector", feature = "UnityEngine+HideInInspector")]
    class HideInInspector: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
