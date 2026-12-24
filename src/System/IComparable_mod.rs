use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IComparable")]
cordl_type! {
    #[il2cpp("System", "IComparable", feature = "System+IComparable")]
    interface IComparable, contract = IComparable_Methods {
        methods {
            virtual(0) fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
