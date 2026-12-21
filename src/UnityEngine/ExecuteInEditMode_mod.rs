use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ExecuteInEditMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExecuteInEditMode", feature = "UnityEngine+ExecuteInEditMode")]
    class ExecuteInEditMode: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
