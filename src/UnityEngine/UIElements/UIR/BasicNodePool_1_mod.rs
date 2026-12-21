use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BasicNodePool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BasicNodePool`1", feature = "UnityEngine+UIElements+UIR+BasicNodePool_1")]
    class BasicNodePool_1<T>: crate::UnityEngine::UIElements::UIR::LinkedPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<T>>> {
        methods {
            static fn Create() -> __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<T>>;
            ctor fn New();
            static fn Reset(node: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<T>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
