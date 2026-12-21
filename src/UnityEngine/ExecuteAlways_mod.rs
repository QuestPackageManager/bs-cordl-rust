use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ExecuteAlways")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExecuteAlways", feature = "UnityEngine+ExecuteAlways")]
    class ExecuteAlways: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
