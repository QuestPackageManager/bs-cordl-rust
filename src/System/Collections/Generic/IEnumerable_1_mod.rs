use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IEnumerable_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IEnumerable`1", feature = "System+Collections+Generic+IEnumerable_1")]
    interface IEnumerable_1<T>, contract = IEnumerable_1_Methods {
        implements {
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
        }
    }
}
