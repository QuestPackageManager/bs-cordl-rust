use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IEquatableByReference_1")]
cordl_type! {
    #[il2cpp("", "IEquatableByReference`1", feature = "IEquatableByReference_1")]
    interface IEquatableByReference_1<T>, contract = IEquatableByReference_1_Methods {
        methods {
            virtual(0) fn Equals(other: __il::ByRef<T>) -> bool;
        }
    }
}
