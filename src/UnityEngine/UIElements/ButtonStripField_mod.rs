use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ButtonStripField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ButtonStripField", feature = "UnityEngine+UIElements+ButtonStripField")]
    class ButtonStripField: crate::UnityEngine::UIElements::BaseField_1<i32> {
        fields {
            pub m_Buttons: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Button>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ButtonStripField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::ButtonStripField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+ButtonStripField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::ButtonStripField_UxmlTraits;
        }
        methods {
            ctor fn New();
            inst fn RefreshButtonsState();
            virtual(153) fn SetValueWithoutNotify(newValue: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ButtonStripField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ButtonStripField/UxmlFactory", feature = "UnityEngine+UIElements+ButtonStripField+UxmlFactory")]
    class ButtonStripField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::ButtonStripField>, __il::Gc<crate::UnityEngine::UIElements::ButtonStripField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ButtonStripField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ButtonStripField/UxmlTraits", feature = "UnityEngine+UIElements+ButtonStripField+UxmlTraits")]
    class ButtonStripField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<i32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
