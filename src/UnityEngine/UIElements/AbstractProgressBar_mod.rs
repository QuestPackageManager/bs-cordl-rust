use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+AbstractProgressBar")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "AbstractProgressBar", feature = "UnityEngine+UIElements+AbstractProgressBar")]
    class AbstractProgressBar: crate::UnityEngine::UIElements::BindableElement, contract = AbstractProgressBar_Methods {
        implements {
            crate::UnityEngine::UIElements::INotifyValueChanged_1<f32>,
        }
        fields {
            pub m_Background: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Progress: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Title: __il::Gc<crate::UnityEngine::UIElements::Label>,
            pub m_LowValue: f32,
            pub m_HighValue: f32,
            pub m_Value: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+AbstractProgressBar+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::AbstractProgressBar_UxmlTraits;
        }
        methods {
            inst fn CalculateOppositeProgressWidth(width: f32) -> f32;
            ctor fn New();
            inst fn OnGeometryChanged(e: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn SetProgress(p: f32);
            inst fn SetValueWithoutNotify(newValue: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_highValue() -> f32;
            inst fn get_lowValue() -> f32;
            inst fn get_title() -> __il::Gc<__il::Il2CppString>;
            virtual(146) fn get_value() -> f32;
            inst fn set_highValue(value: f32);
            inst fn set_lowValue(value: f32);
            inst fn set_title(value: __il::Gc<__il::Il2CppString>);
            virtual(147) fn set_value(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+AbstractProgressBar+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "AbstractProgressBar/UxmlTraits", feature = "UnityEngine+UIElements+AbstractProgressBar+UxmlTraits")]
    class AbstractProgressBar_UxmlTraits: crate::UnityEngine::UIElements::BindableElement_UxmlTraits {
        fields {
            pub m_LowValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_HighValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_Value: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_Title: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
