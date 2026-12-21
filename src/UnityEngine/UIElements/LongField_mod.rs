use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+LongField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "LongField", feature = "UnityEngine+UIElements+LongField")]
    class LongField: crate::UnityEngine::UIElements::TextValueField_1<i64> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+LongField+LongInput")]
            pub LongInput = crate::UnityEngine::UIElements::LongField_LongInput;
            #[cfg(feature = "UnityEngine+UIElements+LongField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::LongField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+LongField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::LongField_UxmlTraits;
        }
        methods {
            virtual(170) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: i64);
            virtual(171) fn CanTryParse(textString: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32);
            virtual(162) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> i64;
            virtual(161) fn ValueToString(v: i64) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32) = ".ctor";
            inst fn get_longInput() -> __il::Gc<crate::UnityEngine::UIElements::LongField_LongInput>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+LongField+LongInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "LongField/LongInput", feature = "UnityEngine+UIElements+LongField+LongInput")]
    class LongField_LongInput: crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<i64> {
        methods {
            virtual(144) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: i64);
            inst fn ClampMinMaxLongValue(niceDelta: i64, value: i64) -> i64;
            ctor fn New();
            virtual(141) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> i64;
            virtual(145) fn ValueToString(v: i64) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(143) fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parentLongField() -> __il::Gc<crate::UnityEngine::UIElements::LongField>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+LongField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "LongField/UxmlFactory", feature = "UnityEngine+UIElements+LongField+UxmlFactory")]
    class LongField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::LongField>, __il::Gc<crate::UnityEngine::UIElements::LongField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+LongField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "LongField/UxmlTraits", feature = "UnityEngine+UIElements+LongField+UxmlTraits")]
    class LongField_UxmlTraits: crate::UnityEngine::UIElements::TextValueFieldTraits_2<i64, __il::Gc<crate::UnityEngine::UIElements::UxmlLongAttributeDescription>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
