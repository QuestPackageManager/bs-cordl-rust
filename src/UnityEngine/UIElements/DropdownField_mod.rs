use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DropdownField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DropdownField", feature = "UnityEngine+UIElements+DropdownField")]
    class DropdownField: crate::UnityEngine::UIElements::PopupField_1<__il::Gc<__il::Il2CppString>> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+DropdownField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::DropdownField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+DropdownField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::DropdownField_UxmlTraits;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DropdownField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DropdownField/UxmlFactory", feature = "UnityEngine+UIElements+DropdownField+UxmlFactory")]
    class DropdownField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::DropdownField>, __il::Gc<crate::UnityEngine::UIElements::DropdownField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DropdownField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DropdownField/UxmlTraits", feature = "UnityEngine+UIElements+DropdownField+UxmlTraits")]
    class DropdownField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<__il::Gc<__il::Il2CppString>> {
        fields {
            pub m_Index: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_Choices: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
