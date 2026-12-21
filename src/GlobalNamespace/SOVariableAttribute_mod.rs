use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SOVariableAttribute")]
cordl_type! {
    #[il2cpp("", "SOVariableAttribute", feature = "SOVariableAttribute")]
    class SOVariableAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
