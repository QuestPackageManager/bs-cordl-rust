use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Observable_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Observable`1", feature = "UnityEngine+Rendering+Observable_1")]
    struct Observable_1<T> {
        fields {
            pub onValueChanged: __il::Gc<crate::System::Action_1<T>>,
            pub m_Value: T,
        }
        methods {
            inst fn _ctor(newValue: T) = ".ctor";
            inst fn add_onValueChanged(value: __il::Gc<crate::System::Action_1<T>>);
            inst fn get_value() -> T;
            inst fn remove_onValueChanged(value: __il::Gc<crate::System::Action_1<T>>);
            inst fn set_value(value: T);
        }
    }
}
