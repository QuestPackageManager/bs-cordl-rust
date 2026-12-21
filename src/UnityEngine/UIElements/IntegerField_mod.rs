use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IntegerField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IntegerField", feature = "UnityEngine+UIElements+IntegerField")]
    class IntegerField: crate::UnityEngine::UIElements::TextValueField_1<i32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+IntegerField+IntegerInput")]
            pub IntegerInput = crate::UnityEngine::UIElements::IntegerField_IntegerInput;
            #[cfg(feature = "UnityEngine+UIElements+IntegerField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::IntegerField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+IntegerField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::IntegerField_UxmlTraits;
        }
        methods {
            virtual(164) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: i32);
            virtual(165) fn CanTryParse(textString: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32);
            virtual(156) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(155) fn ValueToString(v: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32) = ".ctor";
            inst fn get_integerInput() -> __il::Gc<crate::UnityEngine::UIElements::IntegerField_IntegerInput>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IntegerField+IntegerInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IntegerField/IntegerInput", feature = "UnityEngine+UIElements+IntegerField+IntegerInput")]
    class IntegerField_IntegerInput: crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<i32> {
        methods {
            virtual(139) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: i32);
            ctor fn New();
            virtual(136) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(140) fn ValueToString(v: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(138) fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parentIntegerField() -> __il::Gc<crate::UnityEngine::UIElements::IntegerField>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IntegerField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IntegerField/UxmlFactory", feature = "UnityEngine+UIElements+IntegerField+UxmlFactory")]
    class IntegerField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::IntegerField>, __il::Gc<crate::UnityEngine::UIElements::IntegerField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IntegerField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IntegerField/UxmlTraits", feature = "UnityEngine+UIElements+IntegerField+UxmlTraits")]
    class IntegerField_UxmlTraits: crate::UnityEngine::UIElements::TextValueFieldTraits_2<i32, __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
