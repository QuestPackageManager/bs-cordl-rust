use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DoubleField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DoubleField", feature = "UnityEngine+UIElements+DoubleField")]
    class DoubleField: crate::UnityEngine::UIElements::TextValueField_1<f64> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+DoubleField+DoubleInput")]
            pub DoubleInput = crate::UnityEngine::UIElements::DoubleField_DoubleInput;
            #[cfg(feature = "UnityEngine+UIElements+DoubleField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::DoubleField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+DoubleField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::DoubleField_UxmlTraits;
        }
        methods {
            virtual(170) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: f64);
            virtual(171) fn CanTryParse(textString: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32);
            virtual(162) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> f64;
            virtual(161) fn ValueToString(v: f64) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32) = ".ctor";
            inst fn get_doubleInput() -> __il::Gc<crate::UnityEngine::UIElements::DoubleField_DoubleInput>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DoubleField+DoubleInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DoubleField/DoubleInput", feature = "UnityEngine+UIElements+DoubleField+DoubleInput")]
    class DoubleField_DoubleInput: crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<f64> {
        methods {
            virtual(144) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: f64);
            ctor fn New();
            virtual(141) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> f64;
            virtual(145) fn ValueToString(v: f64) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(143) fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parentDoubleField() -> __il::Gc<crate::UnityEngine::UIElements::DoubleField>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DoubleField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DoubleField/UxmlFactory", feature = "UnityEngine+UIElements+DoubleField+UxmlFactory")]
    class DoubleField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::DoubleField>, __il::Gc<crate::UnityEngine::UIElements::DoubleField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DoubleField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DoubleField/UxmlTraits", feature = "UnityEngine+UIElements+DoubleField+UxmlTraits")]
    class DoubleField_UxmlTraits: crate::UnityEngine::UIElements::TextValueFieldTraits_2<f64, __il::Gc<crate::UnityEngine::UIElements::UxmlDoubleAttributeDescription>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
