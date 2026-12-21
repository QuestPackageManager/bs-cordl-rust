use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector4Field")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector4Field", feature = "UnityEngine+UIElements+Vector4Field")]
    class Vector4Field: crate::UnityEngine::UIElements::BaseCompositeField_3<crate::UnityEngine::Vector4, __il::Gc<crate::UnityEngine::UIElements::FloatField>, f32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Vector4Field+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Vector4Field_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Vector4Field+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Vector4Field_UxmlTraits;
        }
        methods {
            virtual(161) fn DescribeFields() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<crate::UnityEngine::Vector4, __il::Gc<crate::UnityEngine::UIElements::FloatField>, f32>>>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector4Field+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector4Field/UxmlFactory", feature = "UnityEngine+UIElements+Vector4Field+UxmlFactory")]
    class Vector4Field_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Vector4Field>, __il::Gc<crate::UnityEngine::UIElements::Vector4Field_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector4Field+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector4Field/UxmlTraits", feature = "UnityEngine+UIElements+Vector4Field+UxmlTraits")]
    class Vector4Field_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::Vector4> {
        fields {
            pub m_XValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_YValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_ZValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_WValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
