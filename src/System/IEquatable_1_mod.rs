use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IEquatable_1")]
cordl_type! {
    #[il2cpp("System", "IEquatable`1", feature = "System+IEquatable_1")]
    interface IEquatable_1<T>, contract = IEquatable_1_Methods {
        methods {
            virtual(0) fn Equals(other: T) -> bool;
        }
    }
}
