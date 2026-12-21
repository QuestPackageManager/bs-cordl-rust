use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FloatField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FloatField", feature = "UnityEngine+UIElements+FloatField")]
    class FloatField: crate::UnityEngine::UIElements::TextValueField_1<f32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+FloatField+FloatInput")]
            pub FloatInput = crate::UnityEngine::UIElements::FloatField_FloatInput;
            #[cfg(feature = "UnityEngine+UIElements+FloatField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::FloatField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+FloatField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::FloatField_UxmlTraits;
        }
        methods {
            virtual(170) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: f32);
            virtual(171) fn CanTryParse(textString: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32);
            virtual(162) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> f32;
            virtual(163) fn UpdateValueFromText();
            virtual(161) fn ValueToString(v: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32) = ".ctor";
            inst fn get_floatInput() -> __il::Gc<crate::UnityEngine::UIElements::FloatField_FloatInput>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FloatField+FloatInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FloatField/FloatInput", feature = "UnityEngine+UIElements+FloatField+FloatInput")]
    class FloatField_FloatInput: crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<f32> {
        methods {
            virtual(144) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: f32);
            ctor fn New();
            virtual(141) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> f32;
            virtual(145) fn ValueToString(v: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(143) fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parentFloatField() -> __il::Gc<crate::UnityEngine::UIElements::FloatField>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FloatField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FloatField/UxmlFactory", feature = "UnityEngine+UIElements+FloatField+UxmlFactory")]
    class FloatField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::FloatField>, __il::Gc<crate::UnityEngine::UIElements::FloatField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FloatField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FloatField/UxmlTraits", feature = "UnityEngine+UIElements+FloatField+UxmlTraits")]
    class FloatField_UxmlTraits: crate::UnityEngine::UIElements::TextValueFieldTraits_2<f32, __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
