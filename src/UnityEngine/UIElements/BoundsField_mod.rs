use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BoundsField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BoundsField", feature = "UnityEngine+UIElements+BoundsField")]
    class BoundsField: crate::UnityEngine::UIElements::BaseField_1<crate::UnityEngine::Bounds> {
        fields {
            pub m_CenterField: __il::Gc<crate::UnityEngine::UIElements::Vector3Field>,
            pub m_ExtentsField: __il::Gc<crate::UnityEngine::UIElements::Vector3Field>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BoundsField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::BoundsField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+BoundsField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::BoundsField_UxmlTraits;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            virtual(159) fn SetValueWithoutNotify(newValue: crate::UnityEngine::Bounds);
            virtual(158) fn UpdateMixedValueContent();
            inst fn __ctor_b__11_0(e: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<crate::UnityEngine::Vector3>>) = "<.ctor>b__11_0";
            inst fn __ctor_b__11_1(e: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<crate::UnityEngine::Vector3>>) = "<.ctor>b__11_1";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BoundsField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BoundsField/UxmlFactory", feature = "UnityEngine+UIElements+BoundsField+UxmlFactory")]
    class BoundsField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::BoundsField>, __il::Gc<crate::UnityEngine::UIElements::BoundsField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BoundsField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BoundsField/UxmlTraits", feature = "UnityEngine+UIElements+BoundsField+UxmlTraits")]
    class BoundsField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::Bounds> {
        fields {
            pub m_CenterXValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_CenterYValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_CenterZValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_ExtentsXValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_ExtentsYValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_ExtentsZValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
