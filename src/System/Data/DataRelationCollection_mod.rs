use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRelationCollection")]
cordl_type! {
    #[il2cpp("System.Data", "DataRelationCollection", feature = "System+Data+DataRelationCollection")]
    class DataRelationCollection: crate::System::Data::InternalDataCollectionBase, contract = DataRelationCollection_Methods {
        fields {
            pub _inTransition: __il::Gc<crate::System::Data::DataRelation>,
            pub _defaultNameIndex: i32,
            pub _onCollectionChangedDelegate: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>,
            pub _onCollectionChangingDelegate: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>,
            pub _objectID: i32,
        }
        types {
            #[cfg(feature = "System+Data+DataRelationCollection+DataSetRelationCollection")]
            pub DataSetRelationCollection = crate::System::Data::DataRelationCollection_DataSetRelationCollection;
            #[cfg(feature = "System+Data+DataRelationCollection+DataTableRelationCollection")]
            pub DataTableRelationCollection = crate::System::Data::DataRelationCollection_DataTableRelationCollection;
        }
        methods {
            inst fn Add(relation: __il::Gc<crate::System::Data::DataRelation>);
            virtual(15) fn AddCore(relation: __il::Gc<crate::System::Data::DataRelation>);
            inst fn AssignName() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn Clear();
            virtual(17) fn Contains(name: __il::Gc<__il::Il2CppString>) -> bool;
            abstract(18) fn GetDataSet() -> __il::Gc<crate::System::Data::DataSet>;
            inst fn InternalIndexOf(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn MakeName(index: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(19) fn OnCollectionChanged(ccevent: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            virtual(20) fn OnCollectionChanging(ccevent: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn RegisterName(name: __il::Gc<__il::Il2CppString>);
            inst fn Remove(relation: __il::Gc<crate::System::Data::DataRelation>);
            inst fn RemoveAt(index: i32);
            virtual(21) fn RemoveCore(relation: __il::Gc<crate::System::Data::DataRelation>);
            inst fn UnregisterName(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn add_CollectionChanged(value: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>);
            abstract(14) fn get_Item_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataRelation> = "get_Item";
            abstract(13) fn get_Item_i32_0(index: i32) -> __il::Gc<crate::System::Data::DataRelation> = "get_Item";
            inst fn get_ObjectID() -> i32;
            inst fn remove_CollectionChanged(value: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>);
        }
    }
}
