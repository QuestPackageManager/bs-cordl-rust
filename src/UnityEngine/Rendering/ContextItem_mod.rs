use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ContextItem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ContextItem", feature = "UnityEngine+Rendering+ContextItem")]
    class ContextItem: __il::Il2CppObject, contract = ContextItem_Methods {
        methods {
            ctor fn New();
            abstract(4) fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
