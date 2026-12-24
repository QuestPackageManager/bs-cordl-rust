use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+INotifyValueChanged_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "INotifyValueChanged`1", feature = "UnityEngine+UIElements+INotifyValueChanged_1")]
    interface INotifyValueChanged_1<T>, contract = INotifyValueChanged_1_Methods {
        methods {
            virtual(2) fn SetValueWithoutNotify(newValue: T);
            virtual(0) fn get_value() -> T;
            virtual(1) fn set_value(value: T);
        }
    }
}
