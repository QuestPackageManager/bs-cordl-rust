use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataViewListener")]
cordl_type! {
    #[il2cpp("System.Data", "DataViewListener", feature = "System+Data+DataViewListener")]
    class DataViewListener: __il::Il2CppObject {
        fields {
            pub _dvWeak: __il::Gc<crate::System::WeakReference>,
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _index: __il::Gc<crate::System::Data::Index>,
            pub _objectID: i32,
        }
        methods {
            inst fn ChildRelationCollectionChanged(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn CleanUp(updateListeners: bool);
            inst fn ColumnCollectionChanged(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn IndexListChanged(e: __il::Gc<crate::System::ComponentModel::ListChangedEventArgs>);
            inst fn MaintainDataView(changedType: crate::System::ComponentModel::ListChangedType, row: __il::Gc<crate::System::Data::DataRow>, trackAddRemove: bool);
            ctor fn New(dv: __il::Gc<crate::System::Data::DataView>);
            inst fn ParentRelationCollectionChanged(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn RegisterListChangedEvent(index: __il::Gc<crate::System::Data::Index>);
            inst fn RegisterListener(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn RegisterMetaDataEvents(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn UnregisterListChangedEvent();
            inst fn UnregisterMetaDataEvents_0() = "UnregisterMetaDataEvents";
            inst fn UnregisterMetaDataEvents__cordl_bool1(updateListeners: bool) = "UnregisterMetaDataEvents";
            inst fn _ctor(dv: __il::Gc<crate::System::Data::DataView>) = ".ctor";
        }
    }
}
