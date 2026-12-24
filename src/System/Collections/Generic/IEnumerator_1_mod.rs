use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IEnumerator_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IEnumerator`1", feature = "System+Collections+Generic+IEnumerator_1")]
    interface IEnumerator_1<T>, contract = IEnumerator_1_Methods {
        implements {
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn get_Current() -> T;
        }
    }
}
