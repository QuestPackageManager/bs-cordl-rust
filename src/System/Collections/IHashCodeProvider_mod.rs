use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IHashCodeProvider")]
cordl_type! {
    #[il2cpp("System.Collections", "IHashCodeProvider", feature = "System+Collections+IHashCodeProvider")]
    interface IHashCodeProvider, contract = IHashCodeProvider_Methods {
        methods {
            virtual(0) fn GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
