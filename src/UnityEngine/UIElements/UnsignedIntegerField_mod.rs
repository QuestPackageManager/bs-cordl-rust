use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsignedIntegerField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsignedIntegerField", feature = "UnityEngine+UIElements+UnsignedIntegerField")]
    class UnsignedIntegerField: crate::UnityEngine::UIElements::TextValueField_1<u32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+UnsignedIntegerField+UnsignedIntegerInput")]
            pub UnsignedIntegerInput = crate::UnityEngine::UIElements::UnsignedIntegerField_UnsignedIntegerInput;
            #[cfg(feature = "UnityEngine+UIElements+UnsignedIntegerField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::UnsignedIntegerField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+UnsignedIntegerField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::UnsignedIntegerField_UxmlTraits;
        }
        methods {
            virtual(170) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: u32);
            virtual(171) fn CanTryParse(textString: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32);
            virtual(162) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> u32;
            virtual(161) fn ValueToString(v: u32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32) = ".ctor";
            inst fn get_integerInput() -> __il::Gc<crate::UnityEngine::UIElements::UnsignedIntegerField_UnsignedIntegerInput>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsignedIntegerField+UnsignedIntegerInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsignedIntegerField/UnsignedIntegerInput", feature = "UnityEngine+UIElements+UnsignedIntegerField+UnsignedIntegerInput")]
    class UnsignedIntegerField_UnsignedIntegerInput: crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<u32> {
        methods {
            virtual(144) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: u32);
            ctor fn New();
            virtual(141) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> u32;
            virtual(145) fn ValueToString(v: u32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(143) fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parentUnsignedIntegerField() -> __il::Gc<crate::UnityEngine::UIElements::UnsignedIntegerField>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsignedIntegerField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsignedIntegerField/UxmlFactory", feature = "UnityEngine+UIElements+UnsignedIntegerField+UxmlFactory")]
    class UnsignedIntegerField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::UnsignedIntegerField>, __il::Gc<crate::UnityEngine::UIElements::UnsignedIntegerField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsignedIntegerField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsignedIntegerField/UxmlTraits", feature = "UnityEngine+UIElements+UnsignedIntegerField+UxmlTraits")]
    class UnsignedIntegerField_UxmlTraits: crate::UnityEngine::UIElements::TextValueFieldTraits_2<u32, __il::Gc<crate::UnityEngine::UIElements::UxmlUnsignedIntAttributeDescription>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
