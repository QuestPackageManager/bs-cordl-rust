use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector3IntField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector3IntField", feature = "UnityEngine+UIElements+Vector3IntField")]
    class Vector3IntField: crate::UnityEngine::UIElements::BaseCompositeField_3<crate::UnityEngine::Vector3Int, __il::Gc<crate::UnityEngine::UIElements::IntegerField>, i32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Vector3IntField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Vector3IntField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Vector3IntField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Vector3IntField_UxmlTraits;
        }
        methods {
            virtual(161) fn DescribeFields() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<crate::UnityEngine::Vector3Int, __il::Gc<crate::UnityEngine::UIElements::IntegerField>, i32>>>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector3IntField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector3IntField/UxmlFactory", feature = "UnityEngine+UIElements+Vector3IntField+UxmlFactory")]
    class Vector3IntField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Vector3IntField>, __il::Gc<crate::UnityEngine::UIElements::Vector3IntField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Vector3IntField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Vector3IntField/UxmlTraits", feature = "UnityEngine+UIElements+Vector3IntField+UxmlTraits")]
    class Vector3IntField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::Vector3Int> {
        fields {
            pub m_XValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_YValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_ZValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
