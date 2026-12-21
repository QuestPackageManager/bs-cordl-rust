use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+CollectionDataNode")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CollectionDataNode", feature = "System+Runtime+Serialization+CollectionDataNode")]
    class CollectionDataNode: crate::System::Runtime::Serialization::DataNode_1<__il::Gc<crate::System::Array>> {
        fields {
            pub items: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::IDataNode>>>,
            pub itemName: __il::Gc<__il::Il2CppString>,
            pub itemNamespace: __il::Gc<__il::Il2CppString>,
            pub _cordl_size: i32,
        }
        methods {
            virtual(23) fn Clear();
            virtual(22) fn GetData(element: __il::Gc<crate::System::Runtime::Serialization::ElementData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ItemName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ItemNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::IDataNode>>>;
            inst fn get_Size() -> i32;
            inst fn set_ItemName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ItemNamespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Items(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::IDataNode>>>);
            inst fn set_Size(value: i32);
        }
    }
}
