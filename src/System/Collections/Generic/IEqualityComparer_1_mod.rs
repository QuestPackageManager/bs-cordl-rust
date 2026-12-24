use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IEqualityComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IEqualityComparer`1", feature = "System+Collections+Generic+IEqualityComparer_1")]
    interface IEqualityComparer_1<T>, contract = IEqualityComparer_1_Methods {
        methods {
            virtual(0) fn Equals(x: T, y: T) -> bool;
            virtual(1) fn GetHashCode(obj: T) -> i32;
        }
    }
}
