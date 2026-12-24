use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IEnumerable")]
cordl_type! {
    #[il2cpp("System.Collections", "IEnumerable", feature = "System+Collections+IEnumerable")]
    interface IEnumerable, contract = IEnumerable_Methods {
        methods {
            virtual(0) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
        }
    }
}
