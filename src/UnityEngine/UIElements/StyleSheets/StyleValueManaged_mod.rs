use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleValueManaged")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleValueManaged", feature = "UnityEngine+UIElements+StyleSheets+StyleValueManaged")]
    struct StyleValueManaged {
        fields {
            pub id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId,
            pub keyword: crate::UnityEngine::UIElements::StyleKeyword,
            pub value: __il::Gc<__il::Il2CppObject>,
        }
    }
}
