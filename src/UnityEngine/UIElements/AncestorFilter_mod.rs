use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+AncestorFilter")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "AncestorFilter", feature = "UnityEngine+UIElements+AncestorFilter")]
    class AncestorFilter: __il::Il2CppObject {
        fields {
            pub m_CountingBloomFilter: crate::UnityEngine::UIElements::CountingBloomFilter,
            pub m_HashStack: __il::Gc<crate::System::Collections::Generic::Stack_1<i32>>,
        }
        methods {
            inst fn AddHash(hash: i32);
            inst fn IsCandidate(complexSel: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>) -> bool;
            ctor fn New();
            inst fn PopElement();
            inst fn PushElement(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor() = ".ctor";
        }
    }
}
