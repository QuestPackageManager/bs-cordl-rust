use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRelationCollection+DataTableRelationCollection")]
cordl_type! {
    #[il2cpp("System.Data", "DataRelationCollection/DataTableRelationCollection", feature = "System+Data+DataRelationCollection+DataTableRelationCollection")]
    class DataRelationCollection_DataTableRelationCollection: crate::System::Data::DataRelationCollection {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _relations: __il::Gc<crate::System::Collections::ArrayList>,
            pub _fParentCollection: bool,
            pub RelationPropertyChanged: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>,
        }
        methods {
            inst fn AddCache(relation: __il::Gc<crate::System::Data::DataRelation>);
            virtual(15) fn AddCore(relation: __il::Gc<crate::System::Data::DataRelation>);
            inst fn EnsureDataSet();
            virtual(18) fn GetDataSet() -> __il::Gc<crate::System::Data::DataSet>;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>, fParentCollection: bool);
            inst fn RemoveCache(relation: __il::Gc<crate::System::Data::DataRelation>);
            virtual(21) fn RemoveCore(relation: __il::Gc<crate::System::Data::DataRelation>);
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>, fParentCollection: bool) = ".ctor";
            inst fn add_RelationPropertyChanged(value: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>);
            virtual(14) fn get_Item_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataRelation> = "get_Item";
            virtual(13) fn get_Item_i32_0(index: i32) -> __il::Gc<crate::System::Data::DataRelation> = "get_Item";
            virtual(12) fn get_List() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn remove_RelationPropertyChanged(value: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>);
        }
    }
}
