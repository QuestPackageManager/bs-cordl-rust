use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlDataContractInterpreter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlDataContractInterpreter", feature = "System+Runtime+Serialization+XmlDataContractInterpreter")]
    class XmlDataContractInterpreter: __il::Il2CppObject {
        fields {
            pub contract: __il::Gc<crate::System::Runtime::Serialization::XmlDataContract>,
        }
        methods {
            inst fn CreateXmlSerializable() -> __il::Gc<crate::System::Xml::Serialization::IXmlSerializable>;
            inst fn GetConstructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            ctor fn New(contract: __il::Gc<crate::System::Runtime::Serialization::XmlDataContract>);
            inst fn _ctor(contract: __il::Gc<crate::System::Runtime::Serialization::XmlDataContract>) = ".ctor";
        }
    }
}
