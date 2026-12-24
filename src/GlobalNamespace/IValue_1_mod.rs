use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IValue_1")]
cordl_type! {
    #[il2cpp("", "IValue`1", feature = "IValue_1")]
    interface IValue_1<T>, contract = IValue_1_Methods {
        methods {
            virtual(0) fn get_value() -> T;
            virtual(1) fn set_value(value: T);
        }
    }
}
