use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector2Field")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector2Field", feature = "UnityEngine+UIElements+Vector2Field")]
    class Vector2Field: crate::UnityEngine::UIElements::BaseCompositeField_3<crate::UnityEngine::Vector2, __il::Gc<crate::UnityEngine::UIElements::FloatField>, f32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Vector2Field+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Vector2Field_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Vector2Field+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Vector2Field_UxmlTraits;
        }
        methods {
            virtual(161) fn DescribeFields() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<crate::UnityEngine::Vector2, __il::Gc<crate::UnityEngine::UIElements::FloatField>, f32>>>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector2Field+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector2Field/UxmlFactory", feature = "UnityEngine+UIElements+Vector2Field+UxmlFactory")]
    class Vector2Field_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Vector2Field>, __il::Gc<crate::UnityEngine::UIElements::Vector2Field_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector2Field+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector2Field/UxmlTraits", feature = "UnityEngine+UIElements+Vector2Field+UxmlTraits")]
    class Vector2Field_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::Vector2> {
        fields {
            pub m_XValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_YValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
