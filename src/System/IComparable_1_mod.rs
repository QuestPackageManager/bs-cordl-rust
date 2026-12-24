use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IComparable_1")]
cordl_type! {
    #[il2cpp("System", "IComparable`1", feature = "System+IComparable_1")]
    interface IComparable_1<T>, contract = IComparable_1_Methods {
        methods {
            virtual(0) fn CompareTo(other: T) -> i32;
        }
    }
}
