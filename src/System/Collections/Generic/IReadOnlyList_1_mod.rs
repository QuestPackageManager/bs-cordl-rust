use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IReadOnlyList_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IReadOnlyList`1", feature = "System+Collections+Generic+IReadOnlyList_1")]
    interface IReadOnlyList_1<T>, contract = IReadOnlyList_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn get_Item(index: i32) -> T;
        }
    }
}
