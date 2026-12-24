use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseBoolField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseBoolField", feature = "UnityEngine+UIElements+BaseBoolField")]
    class BaseBoolField: crate::UnityEngine::UIElements::BaseField_1<bool>, contract = BaseBoolField_Methods {
        fields {
            pub m_Label: __il::Gc<crate::UnityEngine::UIElements::Label>,
            pub m_CheckMark: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Clickable: __il::Gc<crate::UnityEngine::UIElements::Clickable>,
            pub _toggleOnLabelClick_k__BackingField: bool,
            pub _toggleOnTextClick_k__BackingField: bool,
            pub m_OriginalText: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(160) fn InitLabel();
            ctor fn New(label: __il::Gc<__il::Il2CppString>);
            inst fn OnClickEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn OnNavigationSubmit(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationSubmitEvent>);
            virtual(156) fn RegisterEditingCallbacks();
            virtual(159) fn SetValueWithoutNotify(newValue: bool);
            inst fn ShouldIgnoreClick(position: crate::UnityEngine::Vector3) -> bool;
            virtual(161) fn ToggleValue();
            virtual(157) fn UnregisterEditingCallbacks();
            virtual(158) fn UpdateMixedValueContent();
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_toggleOnLabelClick() -> bool;
            inst fn get_toggleOnTextClick() -> bool;
            inst fn set_acceptClicksIfDisabled(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_toggleOnLabelClick(value: bool);
            inst fn set_toggleOnTextClick(value: bool);
        }
    }
}
