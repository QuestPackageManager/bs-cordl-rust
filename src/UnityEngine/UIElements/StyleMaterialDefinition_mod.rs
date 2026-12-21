use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleMaterialDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleMaterialDefinition", feature = "UnityEngine+UIElements+StyleMaterialDefinition")]
    struct StyleMaterialDefinition {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleMaterialDefinition>,
            crate::UnityEngine::UIElements::IStyleValue_1<crate::UnityEngine::UIElements::MaterialDefinition>,
        }
        fields {
            pub m_Value: crate::UnityEngine::UIElements::MaterialDefinition,
            pub m_Keyword: crate::UnityEngine::UIElements::StyleKeyword,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleMaterialDefinition0(other: crate::UnityEngine::UIElements::StyleMaterialDefinition) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppObject_StyleKeyword1(obj: __il::Gc<__il::Il2CppObject>, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_MaterialDefinition0(m: crate::UnityEngine::UIElements::MaterialDefinition) = ".ctor";
            inst fn _ctor_MaterialDefinition_StyleKeyword3(m: crate::UnityEngine::UIElements::MaterialDefinition, keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn _ctor_StyleKeyword2(keyword: crate::UnityEngine::UIElements::StyleKeyword) = ".ctor";
            inst fn get_keyword() -> crate::UnityEngine::UIElements::StyleKeyword;
            inst fn get_value() -> crate::UnityEngine::UIElements::MaterialDefinition;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleMaterialDefinition, rhs: crate::UnityEngine::UIElements::StyleMaterialDefinition) -> bool;
            static fn op_Implicit_MaterialDefinition1(m: crate::UnityEngine::UIElements::MaterialDefinition) -> crate::UnityEngine::UIElements::StyleMaterialDefinition = "op_Implicit";
            static fn op_Implicit_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleMaterialDefinition = "op_Implicit";
            inst fn set_keyword(value: crate::UnityEngine::UIElements::StyleKeyword);
            inst fn set_value(value: crate::UnityEngine::UIElements::MaterialDefinition);
        }
    }
}
