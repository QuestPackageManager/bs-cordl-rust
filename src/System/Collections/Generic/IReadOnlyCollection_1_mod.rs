use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IReadOnlyCollection_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IReadOnlyCollection`1", feature = "System+Collections+Generic+IReadOnlyCollection_1")]
    interface IReadOnlyCollection_1<T>, contract = IReadOnlyCollection_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn get_Count() -> i32;
        }
    }
}
