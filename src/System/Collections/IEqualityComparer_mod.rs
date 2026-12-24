use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IEqualityComparer")]
cordl_type! {
    #[il2cpp("System.Collections", "IEqualityComparer", feature = "System+Collections+IEqualityComparer")]
    interface IEqualityComparer, contract = IEqualityComparer_Methods {
        methods {
            virtual(0) fn Equals(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(1) fn GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
