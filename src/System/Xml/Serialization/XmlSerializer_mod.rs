use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializer")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializer", feature = "System+Xml+Serialization+XmlSerializer")]
    class XmlSerializer: __il::Il2CppObject {
        fields {
            pub customSerializer: bool,
            pub typeMapping: __il::Gc<crate::System::Xml::Serialization::XmlMapping>,
            pub serializerData: __il::Gc<crate::System::Xml::Serialization::XmlSerializer_SerializerData>,
            pub onUnreferencedObject: __il::Gc<crate::System::Xml::Serialization::UnreferencedObjectEventHandler>,
            pub onUnknownAttribute: __il::Gc<crate::System::Xml::Serialization::XmlAttributeEventHandler>,
            pub onUnknownElement: __il::Gc<crate::System::Xml::Serialization::XmlElementEventHandler>,
            pub onUnknownNode: __il::Gc<crate::System::Xml::Serialization::XmlNodeEventHandler>,
        }
        types {
            #[cfg(feature = "System+Xml+Serialization+XmlSerializer+SerializerData")]
            pub SerializerData = crate::System::Xml::Serialization::XmlSerializer_SerializerData;
        }
        methods {
            virtual(8) fn CreateReader_0() -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationReader> = "CreateReader";
            inst fn CreateReader_XmlMapping1(typeMapping: __il::Gc<crate::System::Xml::Serialization::XmlMapping>) -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationReader> = "CreateReader";
            virtual(9) fn CreateWriter_0() -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriter> = "CreateWriter";
            inst fn CreateWriter_XmlMapping1(typeMapping: __il::Gc<crate::System::Xml::Serialization::XmlMapping>) -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriter> = "CreateWriter";
            inst fn Deserialize_TextReader0(textReader: __il::Gc<crate::System::IO::TextReader>) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            inst fn Deserialize_XmlReader1(xmlReader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            virtual(10) fn Deserialize_XmlSerializationReader2(reader: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReader>) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, overrides: __il::Gc<crate::System::Xml::Serialization::XmlAttributeOverrides>, extraTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>);
            virtual(4) fn OnUnknownAttribute(e: __il::Gc<crate::System::Xml::Serialization::XmlAttributeEventArgs>);
            virtual(5) fn OnUnknownElement(e: __il::Gc<crate::System::Xml::Serialization::XmlElementEventArgs>);
            virtual(6) fn OnUnknownNode(e: __il::Gc<crate::System::Xml::Serialization::XmlNodeEventArgs>);
            virtual(7) fn OnUnreferencedObject(e: __il::Gc<crate::System::Xml::Serialization::UnreferencedObjectEventArgs>);
            virtual(11) fn Serialize_Il2CppObject_XmlSerializationWriter0(o: __il::Gc<__il::Il2CppObject>, writer: __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriter>) = "Serialize";
            inst fn Serialize_TextWriter_Il2CppObject1(textWriter: __il::Gc<crate::System::IO::TextWriter>, o: __il::Gc<__il::Il2CppObject>) = "Serialize";
            inst fn Serialize_XmlWriter_Il2CppObject2(xmlWriter: __il::Gc<crate::System::Xml::XmlWriter>, o: __il::Gc<__il::Il2CppObject>) = "Serialize";
            inst fn Serialize_XmlWriter_Il2CppObject_XmlSerializerNamespaces3(xmlWriter: __il::Gc<crate::System::Xml::XmlWriter>, o: __il::Gc<__il::Il2CppObject>, namespaces: __il::Gc<crate::System::Xml::Serialization::XmlSerializerNamespaces>) = "Serialize";
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, overrides: __il::Gc<crate::System::Xml::Serialization::XmlAttributeOverrides>, extraTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Mapping() -> __il::Gc<crate::System::Xml::Serialization::XmlMapping>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializer+SerializerData")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializer/SerializerData", feature = "System+Xml+Serialization+XmlSerializer+SerializerData")]
    class XmlSerializer_SerializerData: __il::Il2CppObject {
        fields {
            pub ReaderMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub WriterType: __il::Gc<crate::System::Type>,
            pub WriterMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub Implementation: __il::Gc<crate::System::Xml::Serialization::XmlSerializerImplementation>,
        }
        methods {
            inst fn CreateWriter() -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriter>;
        }
    }
}
