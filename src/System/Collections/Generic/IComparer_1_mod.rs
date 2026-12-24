use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IComparer`1", feature = "System+Collections+Generic+IComparer_1")]
    interface IComparer_1<T>, contract = IComparer_1_Methods {
        methods {
            virtual(0) fn Compare(x: T, y: T) -> i32;
        }
    }
}
