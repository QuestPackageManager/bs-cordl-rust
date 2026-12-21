use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRelationCollection+DataSetRelationCollection")]
cordl_type! {
    #[il2cpp("System.Data", "DataRelationCollection/DataSetRelationCollection", feature = "System+Data+DataRelationCollection+DataSetRelationCollection")]
    class DataRelationCollection_DataSetRelationCollection: crate::System::Data::DataRelationCollection {
        fields {
            pub _dataSet: __il::Gc<crate::System::Data::DataSet>,
            pub _relations: __il::Gc<crate::System::Collections::ArrayList>,
            pub _delayLoadingRelations: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRelation>>>,
        }
        methods {
            virtual(15) fn AddCore(relation: __il::Gc<crate::System::Data::DataRelation>);
            virtual(16) fn Clear();
            virtual(18) fn GetDataSet() -> __il::Gc<crate::System::Data::DataSet>;
            ctor fn New(dataSet: __il::Gc<crate::System::Data::DataSet>);
            virtual(21) fn RemoveCore(relation: __il::Gc<crate::System::Data::DataRelation>);
            inst fn _ctor(dataSet: __il::Gc<crate::System::Data::DataSet>) = ".ctor";
            virtual(14) fn get_Item_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataRelation> = "get_Item";
            virtual(13) fn get_Item_i32_0(index: i32) -> __il::Gc<crate::System::Data::DataRelation> = "get_Item";
            virtual(12) fn get_List() -> __il::Gc<crate::System::Collections::ArrayList>;
        }
    }
}
