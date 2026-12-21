use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RepeatButton")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RepeatButton", feature = "UnityEngine+UIElements+RepeatButton")]
    class RepeatButton: crate::UnityEngine::UIElements::TextElement {
        fields {
            pub m_Clickable: __il::Gc<crate::UnityEngine::UIElements::Clickable>,
            pub m_AcceptClicksIfDisabled: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+RepeatButton+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::RepeatButton_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+RepeatButton+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::RepeatButton_UxmlTraits;
        }
        methods {
            inst fn AddAction(clickEvent: __il::Gc<crate::System::Action>);
            ctor fn New_0();
            ctor fn New_Action_i64_i64_1(clickEvent: __il::Gc<crate::System::Action>, delay: i64, interval: i64);
            inst fn SetAction(clickEvent: __il::Gc<crate::System::Action>, delay: i64, interval: i64);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Action_i64_i64_1(clickEvent: __il::Gc<crate::System::Action>, delay: i64, interval: i64) = ".ctor";
            inst fn set_acceptClicksIfDisabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RepeatButton+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RepeatButton/UxmlFactory", feature = "UnityEngine+UIElements+RepeatButton+UxmlFactory")]
    class RepeatButton_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::RepeatButton>, __il::Gc<crate::UnityEngine::UIElements::RepeatButton_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RepeatButton+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RepeatButton/UxmlTraits", feature = "UnityEngine+UIElements+RepeatButton+UxmlTraits")]
    class RepeatButton_UxmlTraits: crate::UnityEngine::UIElements::TextElement_UxmlTraits {
        fields {
            pub m_Delay: __il::Gc<crate::UnityEngine::UIElements::UxmlLongAttributeDescription>,
            pub m_Interval: __il::Gc<crate::UnityEngine::UIElements::UxmlLongAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
