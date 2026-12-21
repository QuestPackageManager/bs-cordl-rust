use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Scripting+PreserveAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Scripting", "PreserveAttribute", feature = "UnityEngine+Scripting+PreserveAttribute")]
    class PreserveAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
