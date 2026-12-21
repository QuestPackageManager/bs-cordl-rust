use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ScopedKnownTypes")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ScopedKnownTypes", feature = "System+Runtime+Serialization+ScopedKnownTypes")]
    struct ScopedKnownTypes {
        fields {
            pub dataContractDictionaries: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>>>,
            pub count: i32,
        }
        methods {
            inst fn GetDataContract(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn Pop();
            inst fn Push(dataContractDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>);
        }
    }
}
