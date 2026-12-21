use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BoundsIntField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BoundsIntField", feature = "UnityEngine+UIElements+BoundsIntField")]
    class BoundsIntField: crate::UnityEngine::UIElements::BaseField_1<crate::UnityEngine::BoundsInt> {
        fields {
            pub m_PositionField: __il::Gc<crate::UnityEngine::UIElements::Vector3IntField>,
            pub m_SizeField: __il::Gc<crate::UnityEngine::UIElements::Vector3IntField>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BoundsIntField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::BoundsIntField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+BoundsIntField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::BoundsIntField_UxmlTraits;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            virtual(159) fn SetValueWithoutNotify(newValue: crate::UnityEngine::BoundsInt);
            virtual(158) fn UpdateMixedValueContent();
            inst fn __ctor_b__11_0(e: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<crate::UnityEngine::Vector3Int>>) = "<.ctor>b__11_0";
            inst fn __ctor_b__11_1(e: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<crate::UnityEngine::Vector3Int>>) = "<.ctor>b__11_1";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BoundsIntField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BoundsIntField/UxmlFactory", feature = "UnityEngine+UIElements+BoundsIntField+UxmlFactory")]
    class BoundsIntField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::BoundsIntField>, __il::Gc<crate::UnityEngine::UIElements::BoundsIntField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BoundsIntField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BoundsIntField/UxmlTraits", feature = "UnityEngine+UIElements+BoundsIntField+UxmlTraits")]
    class BoundsIntField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::BoundsInt> {
        fields {
            pub m_PositionXValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_PositionYValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_PositionZValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_SizeXValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_SizeYValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_SizeZValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
