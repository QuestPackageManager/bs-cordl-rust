use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+JsonParser")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "JsonParser", feature = "UnityEngine+InputSystem+Utilities+JsonParser")]
    struct JsonParser {
        fields {
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_Length: i32,
            pub m_Position: i32,
            pub m_MatchAnyElementInArray: bool,
            pub m_DryRun: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+JsonParser+JsonString")]
            pub JsonString = crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString;
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+JsonParser+JsonValue")]
            pub JsonValue = crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue;
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+JsonParser+JsonValueType")]
            pub JsonValueType = crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValueType;
        }
        methods {
            inst fn CurrentPropertyHasValueEqualTo(expectedValue: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue) -> bool;
            inst fn NavigateToProperty(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn ParseArrayValue(result: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>) -> bool;
            inst fn ParseBooleanValue(result: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>) -> bool;
            inst fn ParseNullValue(result: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>) -> bool;
            inst fn ParseNumber(result: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>) -> bool;
            inst fn ParseObjectValue(result: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>) -> bool;
            inst fn ParseStringValue(result: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>) -> bool;
            inst fn ParseToken(token: __il::Il2CppChar) -> bool;
            inst fn ParseValue_0() -> bool = "ParseValue";
            inst fn ParseValue_ByRefMut1(result: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>) -> bool = "ParseValue";
            inst fn Reset();
            inst fn SkipString(text: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn SkipToValue() -> bool;
            inst fn SkipWhitespace();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(json: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_isAtEnd() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+JsonParser+JsonString")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "JsonParser/JsonString", feature = "UnityEngine+InputSystem+Utilities+JsonParser+JsonString")]
    struct JsonParser_JsonString {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString>,
        }
        fields {
            pub text: crate::UnityEngine::InputSystem::Utilities::Substring,
            pub hasEscapes: bool,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_JsonParser_JsonString0(other: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString, right: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString) -> bool;
            static fn op_Implicit(str: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString, right: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+JsonParser+JsonValue")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "JsonParser/JsonValue", feature = "UnityEngine+InputSystem+Utilities+JsonParser+JsonValue")]
    struct JsonParser_JsonValue {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>,
        }
        fields {
            pub _cordl_type: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValueType,
            pub boolValue: bool,
            pub realValue: f64,
            pub integerValue: i64,
            pub stringValue: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString,
            pub arrayValue: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>>,
            pub objectValue: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>>,
            pub anyValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject2(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn Equals_Il2CppObject_JsonParser_JsonValue1(obj: __il::Gc<__il::Il2CppObject>, value: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue) -> bool = "Equals";
            inst fn Equals_JsonParser_JsonValue0(other: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn ToBoolean() -> bool;
            inst fn ToDouble() -> f64;
            inst fn ToInteger() -> i64;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue, right: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue) -> bool;
            static fn op_Implicit_Dictionary_2_6(obj: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>>) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue = "op_Implicit";
            static fn op_Implicit_Enum7(val: __il::Gc<crate::System::Enum>) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue = "op_Implicit";
            static fn op_Implicit_Il2CppString3(str: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue = "op_Implicit";
            static fn op_Implicit_JsonParser_JsonString4(str: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue = "op_Implicit";
            static fn op_Implicit_List_1_5(array: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue>>) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue = "op_Implicit";
            static fn op_Implicit__cordl_bool0(val: bool) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue = "op_Implicit";
            static fn op_Implicit_f64_2(val: f64) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue = "op_Implicit";
            static fn op_Implicit_i64_1(val: i64) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue = "op_Implicit";
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue, right: crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonValue) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+JsonParser+JsonValueType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "JsonParser/JsonValueType")]
    enum JsonParser_JsonValueType: i32 {
        Any = 7i32,
        Array = 5i32,
        Bool = 1i32,
        Integer = 3i32,
        None = 0i32,
        Object = 6i32,
        Real = 2i32,
        String = 4i32,
    }
}
