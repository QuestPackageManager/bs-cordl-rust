use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextValueField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextValueField`1", feature = "UnityEngine+UIElements+TextValueField_1")]
    class TextValueField_1<TValueType>: crate::UnityEngine::UIElements::TextInputBaseField_1<TValueType> {
        implements {
            crate::UnityEngine::UIElements::IValueField_1<TValueType>,
        }
        fields {
            pub m_Dragger: __il::Gc<crate::UnityEngine::UIElements::BaseFieldMouseDragger>,
            pub m_UpdateTextFromValue: bool,
            pub m_ForceUpdateDisplay: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextValueField_1+TextValueInput")]
            pub TextValueInput = crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<TValueType>;
        }
        methods {
            inst fn AddLabelDragger<TDraggerType>();
            virtual(164) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: TValueType);
            virtual(165) fn CanTryParse(textString: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn EnableLabelDragger(enable: bool);
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(label: __il::Gc<__il::Il2CppString>, maxLength: i32, textValueInput: __il::Gc<crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<TValueType>>);
            inst fn OnIsReadOnlyChanged(newValue: bool);
            virtual(132) fn OnViewDataReady();
            virtual(150) fn RegisterEditingCallbacks();
            virtual(153) fn SetValueWithoutNotify(newValue: TValueType);
            inst fn StartDragging();
            inst fn StopDragging();
            virtual(151) fn UnregisterEditingCallbacks();
            virtual(158) fn UpdateTextFromValue();
            virtual(157) fn UpdateValueFromText();
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>, maxLength: i32, textValueInput: __il::Gc<crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<TValueType>>) = ".ctor";
            inst fn get_formatString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textValueInput() -> __il::Gc<crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<TValueType>>;
            inst fn set_formatString(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextValueField_1+TextValueInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextValueField`1/TextValueInput", feature = "UnityEngine+UIElements+TextValueField_1+TextValueInput")]
    class TextValueField_1_TextValueInput<TValueType>: crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<TValueType> {
        fields {
            pub _formatString_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(137) fn AcceptCharacter(c: char) -> bool;
            virtual(139) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: TValueType);
            ctor fn New();
            inst fn StartDragging();
            inst fn StopDragging();
            virtual(136) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> TValueType;
            virtual(140) fn ValueToString(value: TValueType) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(138) fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_formatString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textValueFieldParent() -> __il::Gc<crate::UnityEngine::UIElements::TextValueField_1<TValueType>>;
            inst fn set_formatString(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
