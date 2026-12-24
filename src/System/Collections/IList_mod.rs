use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IList")]
cordl_type! {
    #[il2cpp("System.Collections", "IList", feature = "System+Collections+IList")]
    interface IList, contract = IList_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(2) fn Add(value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(4) fn Clear();
            virtual(3) fn Contains(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(7) fn IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(8) fn Insert(index: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(9) fn Remove(value: __il::Gc<__il::Il2CppObject>);
            virtual(10) fn RemoveAt(index: i32);
            virtual(6) fn get_IsFixedSize() -> bool;
            virtual(5) fn get_IsReadOnly() -> bool;
            virtual(0) fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
