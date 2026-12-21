use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Attributes")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "Attributes", feature = "System+Runtime+Serialization+Attributes")]
    class Attributes: __il::Il2CppObject {
        fields {
            pub Id: __il::Gc<__il::Il2CppString>,
            pub Ref: __il::Gc<__il::Il2CppString>,
            pub XsiTypeName: __il::Gc<__il::Il2CppString>,
            pub XsiTypeNamespace: __il::Gc<__il::Il2CppString>,
            pub XsiTypePrefix: __il::Gc<__il::Il2CppString>,
            pub XsiNil: bool,
            pub ClrAssembly: __il::Gc<__il::Il2CppString>,
            pub ClrType: __il::Gc<__il::Il2CppString>,
            pub ArraySZSize: i32,
            pub FactoryTypeName: __il::Gc<__il::Il2CppString>,
            pub FactoryTypeNamespace: __il::Gc<__il::Il2CppString>,
            pub FactoryTypePrefix: __il::Gc<__il::Il2CppString>,
            pub UnrecognizedAttributesFound: bool,
        }
        methods {
            ctor fn New();
            inst fn Read(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn ReadArraySize(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn ReadFactoryType(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn ReadId(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn ReadRef(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn ReadXsiNil(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn ReadXsiType(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
