use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ISerializableDataNode")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ISerializableDataNode", feature = "System+Runtime+Serialization+ISerializableDataNode")]
    class ISerializableDataNode: crate::System::Runtime::Serialization::DataNode_1<__il::Gc<__il::Il2CppObject>> {
        fields {
            pub factoryTypeName: __il::Gc<__il::Il2CppString>,
            pub factoryTypeNamespace: __il::Gc<__il::Il2CppString>,
            pub members: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::ISerializableDataMember>>>,
        }
        methods {
            virtual(23) fn Clear();
            virtual(22) fn GetData(element: __il::Gc<crate::System::Runtime::Serialization::ElementData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_FactoryTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FactoryTypeNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Members() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::ISerializableDataMember>>>;
            inst fn set_FactoryTypeName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_FactoryTypeNamespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Members(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Runtime::Serialization::ISerializableDataMember>>>);
        }
    }
}
