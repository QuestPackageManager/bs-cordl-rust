use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ParameterBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ParameterBinding", feature = "UnityEngine+UIElements+ParameterBinding")]
    struct ParameterBinding {
        fields {
            pub m_Index: i32,
            pub m_Name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn get_index() -> i32;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_index(value: i32);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
