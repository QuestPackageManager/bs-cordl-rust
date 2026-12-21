use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RectIntField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RectIntField", feature = "UnityEngine+UIElements+RectIntField")]
    class RectIntField: crate::UnityEngine::UIElements::BaseCompositeField_3<crate::UnityEngine::RectInt, __il::Gc<crate::UnityEngine::UIElements::IntegerField>, i32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+RectIntField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::RectIntField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+RectIntField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::RectIntField_UxmlTraits;
        }
        methods {
            virtual(161) fn DescribeFields() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<crate::UnityEngine::RectInt, __il::Gc<crate::UnityEngine::UIElements::IntegerField>, i32>>>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RectIntField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RectIntField/UxmlFactory", feature = "UnityEngine+UIElements+RectIntField+UxmlFactory")]
    class RectIntField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::RectIntField>, __il::Gc<crate::UnityEngine::UIElements::RectIntField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RectIntField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RectIntField/UxmlTraits", feature = "UnityEngine+UIElements+RectIntField+UxmlTraits")]
    class RectIntField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::RectInt> {
        fields {
            pub m_XValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_YValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_WValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_HValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
