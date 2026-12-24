use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationWriter")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationWriter", feature = "System+Xml+Serialization+XmlSerializationWriter")]
    class XmlSerializationWriter: crate::System::Xml::Serialization::XmlSerializationGeneratedCode, contract = XmlSerializationWriter_Methods {
        fields {
            pub idGenerator: __il::Gc<crate::System::Runtime::Serialization::ObjectIDGenerator>,
            pub qnameCount: i32,
            pub topLevelElement: bool,
            pub namespaces: __il::Gc<crate::System::Collections::ArrayList>,
            pub writer: __il::Gc<crate::System::Xml::XmlWriter>,
            pub referencedElements: __il::Gc<crate::System::Collections::Queue>,
            pub callbacks: __il::Gc<crate::System::Collections::Hashtable>,
            pub serializedObjects: __il::Gc<crate::System::Collections::Hashtable>,
        }
        types {
            #[cfg(feature = "System+Xml+Serialization+XmlSerializationWriter+WriteCallbackInfo")]
            pub WriteCallbackInfo = crate::System::Xml::Serialization::XmlSerializationWriter_WriteCallbackInfo;
        }
        methods {
            inst fn AddWriteCallback(_cordl_type: __il::Gc<crate::System::Type>, typeName: __il::Gc<__il::Il2CppString>, typeNs: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriteCallback>);
            inst fn AlreadyQueued(ob: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CheckReferenceQueue();
            inst fn CreateUnknownAnyElementException(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            inst fn CreateUnknownTypeException_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Exception> = "CreateUnknownTypeException";
            inst fn CreateUnknownTypeException_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception> = "CreateUnknownTypeException";
            inst fn FromXmlQualifiedName(xmlQualifiedName: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetId(o: __il::Gc<__il::Il2CppObject>, addToReferencesList: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn GetNamespacePrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetQualifiedName(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            abstract(4) fn InitCallbacks();
            inst fn Initialize(writer: __il::Gc<crate::System::Xml::XmlWriter>, nss: __il::Gc<crate::System::Xml::Serialization::XmlSerializerNamespaces>);
            inst fn IsPrimitiveArray(td: __il::Gc<crate::System::Xml::Serialization::TypeData>) -> bool;
            ctor fn New();
            inst fn TopLevelElement();
            inst fn WriteArray(o: __il::Gc<__il::Il2CppObject>, td: __il::Gc<crate::System::Xml::Serialization::TypeData>);
            inst fn WriteAttribute_Il2CppString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttribute";
            inst fn WriteAttribute_Il2CppString_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttribute";
            inst fn WriteElementEncoded(node: __il::Gc<crate::System::Xml::XmlNode>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, isNullable: bool, any: bool);
            inst fn WriteElementLiteral(node: __il::Gc<crate::System::Xml::XmlNode>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, isNullable: bool, any: bool);
            inst fn WriteElementQualifiedName_Il2CppString_Il2CppString_XmlQualifiedName0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>) = "WriteElementQualifiedName";
            inst fn WriteElementQualifiedName_XmlQualifiedName1(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>, xsiType: __il::Gc<crate::System::Xml::XmlQualifiedName>) = "WriteElementQualifiedName";
            inst fn WriteElementString_Il2CppString_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteElementString";
            inst fn WriteElementString_XmlQualifiedName1(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, xsiType: __il::Gc<crate::System::Xml::XmlQualifiedName>) = "WriteElementString";
            inst fn WriteEndElement_0() = "WriteEndElement";
            inst fn WriteEndElement_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) = "WriteEndElement";
            inst fn WriteNamespaceDeclarations(xmlns: __il::Gc<crate::System::Xml::Serialization::XmlSerializerNamespaces>);
            inst fn WriteNullTagEncoded(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn WriteNullTagLiteral(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn WriteNullableQualifiedNameEncoded(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>, xsiType: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn WriteNullableQualifiedNameLiteral(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn WriteNullableStringEncoded(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, xsiType: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn WriteNullableStringLiteral(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn WritePotentiallyReferencingElement(n: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>, ambientType: __il::Gc<crate::System::Type>, suppressReference: bool, isNullable: bool);
            inst fn WriteReferencedElements();
            inst fn WriteReferencingElement(n: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>, isNullable: bool);
            inst fn WriteSerializable_IXmlSerializable_Il2CppString_Il2CppString__cordl_bool0(serializable: __il::Gc<crate::System::Xml::Serialization::IXmlSerializable>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, isNullable: bool) = "WriteSerializable";
            inst fn WriteSerializable__cordl_bool1(serializable: __il::Gc<crate::System::Xml::Serialization::IXmlSerializable>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, isNullable: bool, wrapped: bool) = "WriteSerializable";
            inst fn WriteStartDocument();
            inst fn WriteStartElement_Il2CppObject2(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>) = "WriteStartElement";
            inst fn WriteStartElement_Il2CppObject__cordl_bool3(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>, writePrefixed: bool) = "WriteStartElement";
            inst fn WriteStartElement_Il2CppObject__cordl_bool_ICollection4(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>, writePrefixed: bool, namespaces: __il::Gc<crate::System::Collections::ICollection>) = "WriteStartElement";
            inst fn WriteStartElement_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            inst fn WriteStartElement__cordl_bool1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, writePrefixed: bool) = "WriteStartElement";
            inst fn WriteTypedPrimitive(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>, xsiType: bool);
            inst fn WriteValue(value: __il::Gc<__il::Il2CppString>);
            inst fn WriteXmlAttribute(node: __il::Gc<crate::System::Xml::XmlNode>, container: __il::Gc<__il::Il2CppObject>);
            inst fn WriteXmlNode(node: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn WriteXsiType(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_Writer() -> __il::Gc<crate::System::Xml::XmlWriter>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationWriter+WriteCallbackInfo")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationWriter/WriteCallbackInfo", feature = "System+Xml+Serialization+XmlSerializationWriter+WriteCallbackInfo")]
    class XmlSerializationWriter_WriteCallbackInfo: __il::Il2CppObject {
        fields {
            pub Type: __il::Gc<crate::System::Type>,
            pub TypeName: __il::Gc<__il::Il2CppString>,
            pub TypeNs: __il::Gc<__il::Il2CppString>,
            pub Callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriteCallback>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
