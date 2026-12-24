use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+ICollection_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "ICollection`1", feature = "System+Collections+Generic+ICollection_1")]
    interface ICollection_1<T>, contract = ICollection_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(2) fn Add(item: T);
            virtual(3) fn Clear();
            virtual(4) fn Contains(item: T) -> bool;
            virtual(5) fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            virtual(6) fn Remove(item: T) -> bool;
            virtual(0) fn get_Count() -> i32;
            virtual(1) fn get_IsReadOnly() -> bool;
        }
    }
}
