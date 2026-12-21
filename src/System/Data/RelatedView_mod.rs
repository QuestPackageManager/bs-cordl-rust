use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+RelatedView")]
cordl_type! {
    #[il2cpp("System.Data", "RelatedView", feature = "System+Data+RelatedView")]
    class RelatedView: crate::System::Data::DataView {
        implements {
            crate::System::Data::IFilter,
        }
        fields {
            pub _parentKey: crate::System::Nullable_1<crate::System::Data::DataKey>,
            pub _childKey: crate::System::Data::DataKey,
            pub _parentRowView: __il::Gc<crate::System::Data::DataRowView>,
            pub _filterValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            virtual(43) fn AddNew() -> __il::Gc<crate::System::Data::DataRowView>;
            virtual(44) fn GetFilter() -> __il::Gc<crate::System::Data::IFilter>;
            inst fn GetParentValues() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn Invoke(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> bool;
            ctor fn New_DataRowView_DataKey_Il2CppArray1(parentRowView: __il::Gc<crate::System::Data::DataRowView>, parentKey: crate::System::Data::DataKey, childKeyColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>);
            ctor fn New_Il2CppArray_Il2CppArray0(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            virtual(47) fn SetIndex(newSort: __il::Gc<__il::Il2CppString>, newRowStates: crate::System::Data::DataViewRowState, newRowFilter: __il::Gc<crate::System::Data::IFilter>);
            inst fn _ctor_DataRowView_DataKey_Il2CppArray1(parentRowView: __il::Gc<crate::System::Data::DataRowView>, parentKey: crate::System::Data::DataKey, childKeyColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray0(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
        }
    }
}
