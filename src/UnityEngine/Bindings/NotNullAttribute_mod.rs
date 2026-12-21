use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+NotNullAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "NotNullAttribute", feature = "UnityEngine+Bindings+NotNullAttribute")]
    class NotNullAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
