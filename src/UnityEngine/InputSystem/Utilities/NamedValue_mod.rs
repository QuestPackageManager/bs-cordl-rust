use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+NamedValue")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "NamedValue", feature = "UnityEngine+InputSystem+Utilities+NamedValue")]
    struct NamedValue {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>,
        }
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _value_k__BackingField: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue,
        }
        consts {
            Separator: &'static str = ",";
        }
        methods {
            static fn ApplyAllToObject<TParameterList>(instance: __il::Gc<__il::Il2CppObject>, parameters: TParameterList);
            inst fn ApplyToObject(instance: __il::Gc<__il::Il2CppObject>);
            inst fn ConvertTo(_cordl_type: crate::System::TypeCode) -> crate::UnityEngine::InputSystem::Utilities::NamedValue;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_NamedValue0(other: crate::UnityEngine::InputSystem::Utilities::NamedValue) -> bool = "Equals";
            static fn From<TValue>(name: __il::Gc<__il::Il2CppString>, value: TValue) -> crate::UnityEngine::InputSystem::Utilities::NamedValue;
            virtual(2) fn GetHashCode() -> i32;
            static fn Parse(str: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Utilities::NamedValue;
            static fn ParseMultiple(parameterString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::NamedValue>>;
            static fn ParseParameter(parameterString: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>) -> crate::UnityEngine::InputSystem::Utilities::NamedValue;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_type() -> crate::System::TypeCode;
            inst fn get_value() -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Utilities::NamedValue, right: crate::UnityEngine::InputSystem::Utilities::NamedValue) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Utilities::NamedValue, right: crate::UnityEngine::InputSystem::Utilities::NamedValue) -> bool;
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_value(value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue);
        }
    }
}
