use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IComparer")]
cordl_type! {
    #[il2cpp("System.Collections", "IComparer", feature = "System+Collections+IComparer")]
    interface IComparer, contract = IComparer_Methods {
        methods {
            virtual(0) fn Compare(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
