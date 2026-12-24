use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+IBindingList")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "IBindingList", feature = "System+ComponentModel+IBindingList")]
    interface IBindingList, contract = IBindingList_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        methods {
            virtual(10) fn AddIndex(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            virtual(1) fn AddNew() -> __il::Gc<__il::Il2CppObject>;
            virtual(11) fn ApplySort(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>, direction: crate::System::ComponentModel::ListSortDirection);
            virtual(12) fn Find(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>, key: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(13) fn RemoveIndex(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            virtual(14) fn RemoveSort();
            virtual(2) fn get_AllowEdit() -> bool;
            virtual(0) fn get_AllowNew() -> bool;
            virtual(3) fn get_AllowRemove() -> bool;
            virtual(7) fn get_IsSorted() -> bool;
            virtual(9) fn get_SortDirection() -> crate::System::ComponentModel::ListSortDirection;
            virtual(8) fn get_SortProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            virtual(4) fn get_SupportsChangeNotification() -> bool;
            virtual(5) fn get_SupportsSearching() -> bool;
            virtual(6) fn get_SupportsSorting() -> bool;
        }
    }
}
