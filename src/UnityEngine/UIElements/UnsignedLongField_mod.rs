use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsignedLongField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsignedLongField", feature = "UnityEngine+UIElements+UnsignedLongField")]
    class UnsignedLongField: crate::UnityEngine::UIElements::TextValueField_1<u64> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+UnsignedLongField+UnsignedLongInput")]
            pub UnsignedLongInput = crate::UnityEngine::UIElements::UnsignedLongField_UnsignedLongInput;
            #[cfg(feature = "UnityEngine+UIElements+UnsignedLongField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::UnsignedLongField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+UnsignedLongField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::UnsignedLongField_UxmlTraits;
        }
        methods {
            virtual(170) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: u64);
            virtual(171) fn CanTryParse(textString: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32);
            virtual(162) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> u64;
            virtual(161) fn ValueToString(v: u64) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32) = ".ctor";
            inst fn get_unsignedLongInput() -> __il::Gc<crate::UnityEngine::UIElements::UnsignedLongField_UnsignedLongInput>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsignedLongField+UnsignedLongInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsignedLongField/UnsignedLongInput", feature = "UnityEngine+UIElements+UnsignedLongField+UnsignedLongInput")]
    class UnsignedLongField_UnsignedLongInput: crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<u64> {
        methods {
            virtual(144) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: u64);
            inst fn ClampToMinMaxULongValue(niceDelta: i64, value: u64) -> u64;
            ctor fn New();
            virtual(141) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> u64;
            virtual(145) fn ValueToString(v: u64) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(143) fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parentUnsignedLongField() -> __il::Gc<crate::UnityEngine::UIElements::UnsignedLongField>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsignedLongField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsignedLongField/UxmlFactory", feature = "UnityEngine+UIElements+UnsignedLongField+UxmlFactory")]
    class UnsignedLongField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::UnsignedLongField>, __il::Gc<crate::UnityEngine::UIElements::UnsignedLongField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsignedLongField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsignedLongField/UxmlTraits", feature = "UnityEngine+UIElements+UnsignedLongField+UxmlTraits")]
    class UnsignedLongField_UxmlTraits: crate::UnityEngine::UIElements::TextValueFieldTraits_2<u64, __il::Gc<crate::UnityEngine::UIElements::UxmlUnsignedLongAttributeDescription>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
