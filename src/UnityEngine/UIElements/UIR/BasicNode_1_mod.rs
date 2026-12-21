use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BasicNode_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BasicNode`1", feature = "UnityEngine+UIElements+UIR+BasicNode_1")]
    class BasicNode_1<T>: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<T>>> {
        fields {
            pub next: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<T>>,
            pub data: T,
        }
        methods {
            inst fn InsertFirst(first: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<T>>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
