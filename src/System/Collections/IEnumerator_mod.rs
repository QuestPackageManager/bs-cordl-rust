use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections", "IEnumerator", feature = "System+Collections+IEnumerator")]
    interface IEnumerator, contract = IEnumerator_Methods {
        methods {
            virtual(0) fn MoveNext() -> bool;
            virtual(2) fn Reset();
            virtual(1) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
