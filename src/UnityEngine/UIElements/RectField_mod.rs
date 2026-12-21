use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RectField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RectField", feature = "UnityEngine+UIElements+RectField")]
    class RectField: crate::UnityEngine::UIElements::BaseCompositeField_3<crate::UnityEngine::Rect, __il::Gc<crate::UnityEngine::UIElements::FloatField>, f32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+RectField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::RectField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+RectField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::RectField_UxmlTraits;
        }
        methods {
            virtual(161) fn DescribeFields() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<crate::UnityEngine::Rect, __il::Gc<crate::UnityEngine::UIElements::FloatField>, f32>>>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RectField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RectField/UxmlFactory", feature = "UnityEngine+UIElements+RectField+UxmlFactory")]
    class RectField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::RectField>, __il::Gc<crate::UnityEngine::UIElements::RectField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RectField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RectField/UxmlTraits", feature = "UnityEngine+UIElements+RectField+UxmlTraits")]
    class RectField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::Rect> {
        fields {
            pub m_XValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_YValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_WValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_HValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
