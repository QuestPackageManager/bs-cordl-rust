use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector2IntField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector2IntField", feature = "UnityEngine+UIElements+Vector2IntField")]
    class Vector2IntField: crate::UnityEngine::UIElements::BaseCompositeField_3<crate::UnityEngine::Vector2Int, __il::Gc<crate::UnityEngine::UIElements::IntegerField>, i32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Vector2IntField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Vector2IntField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Vector2IntField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Vector2IntField_UxmlTraits;
        }
        methods {
            virtual(154) fn DescribeFields() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<crate::UnityEngine::Vector2Int, __il::Gc<crate::UnityEngine::UIElements::IntegerField>, i32>>>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector2IntField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector2IntField/UxmlFactory", feature = "UnityEngine+UIElements+Vector2IntField+UxmlFactory")]
    class Vector2IntField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Vector2IntField>, __il::Gc<crate::UnityEngine::UIElements::Vector2IntField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector2IntField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector2IntField/UxmlTraits", feature = "UnityEngine+UIElements+Vector2IntField+UxmlTraits")]
    class Vector2IntField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::Vector2Int> {
        fields {
            pub m_XValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_YValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
