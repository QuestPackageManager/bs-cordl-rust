use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CustomStyleProperty_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CustomStyleProperty`1", feature = "UnityEngine+UIElements+CustomStyleProperty_1")]
    struct CustomStyleProperty_1<T> {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::CustomStyleProperty_1<T>>,
        }
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Equals_CustomStyleProperty_1_1(other: crate::UnityEngine::UIElements::CustomStyleProperty_1<T>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(propertyName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
