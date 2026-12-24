use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+IList_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "IList`1", feature = "System+Collections+Generic+IList_1")]
    interface IList_1<T>, contract = IList_1_Methods {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(2) fn IndexOf(item: T) -> i32;
            virtual(3) fn Insert(index: i32, item: T);
            virtual(4) fn RemoveAt(index: i32);
            virtual(0) fn get_Item(index: i32) -> T;
            virtual(1) fn set_Item(index: i32, value: T);
        }
    }
}
