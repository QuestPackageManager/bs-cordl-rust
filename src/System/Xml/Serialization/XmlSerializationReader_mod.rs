use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationReader")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationReader", feature = "System+Xml+Serialization+XmlSerializationReader")]
    class XmlSerializationReader: crate::System::Xml::Serialization::XmlSerializationGeneratedCode, contract = XmlSerializationReader_Methods {
        fields {
            pub document: __il::Gc<crate::System::Xml::XmlDocument>,
            pub reader: __il::Gc<crate::System::Xml::XmlReader>,
            pub fixups: __il::Gc<crate::System::Collections::ArrayList>,
            pub collFixups: __il::Gc<crate::System::Collections::Hashtable>,
            pub collItemFixups: __il::Gc<crate::System::Collections::ArrayList>,
            pub typesCallbacks: __il::Gc<crate::System::Collections::Hashtable>,
            pub noIDTargets: __il::Gc<crate::System::Collections::ArrayList>,
            pub targets: __il::Gc<crate::System::Collections::Hashtable>,
            pub delayedListFixups: __il::Gc<crate::System::Collections::Hashtable>,
            pub eventSource: __il::Gc<crate::System::Xml::Serialization::XmlSerializer>,
            pub delayedFixupId: i32,
            pub referencedObjects: __il::Gc<crate::System::Collections::Hashtable>,
            pub readCount: i32,
            pub whileIterationCount: i32,
            pub w3SchemaNS: __il::Gc<__il::Il2CppString>,
            pub w3InstanceNS: __il::Gc<__il::Il2CppString>,
            pub w3InstanceNS2000: __il::Gc<__il::Il2CppString>,
            pub w3InstanceNS1999: __il::Gc<__il::Il2CppString>,
            pub soapNS: __il::Gc<__il::Il2CppString>,
            pub wsdlNS: __il::Gc<__il::Il2CppString>,
            pub nullX: __il::Gc<__il::Il2CppString>,
            pub nil: __il::Gc<__il::Il2CppString>,
            pub typeX: __il::Gc<__il::Il2CppString>,
            pub arrayType: __il::Gc<__il::Il2CppString>,
            pub arrayQName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
        }
        types {
            #[cfg(feature = "System+Xml+Serialization+XmlSerializationReader+CollectionFixup")]
            pub CollectionFixup = crate::System::Xml::Serialization::XmlSerializationReader_CollectionFixup;
            #[cfg(feature = "System+Xml+Serialization+XmlSerializationReader+CollectionItemFixup")]
            pub CollectionItemFixup = crate::System::Xml::Serialization::XmlSerializationReader_CollectionItemFixup;
            #[cfg(feature = "System+Xml+Serialization+XmlSerializationReader+Fixup")]
            pub Fixup = crate::System::Xml::Serialization::XmlSerializationReader_Fixup;
            #[cfg(feature = "System+Xml+Serialization+XmlSerializationReader+WriteCallbackInfo")]
            pub WriteCallbackInfo = crate::System::Xml::Serialization::XmlSerializationReader_WriteCallbackInfo;
        }
        methods {
            inst fn AddFixup_XmlSerializationReader_CollectionFixup0(fixup: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReader_CollectionFixup>) = "AddFixup";
            inst fn AddFixup_XmlSerializationReader_CollectionItemFixup2(fixup: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReader_CollectionItemFixup>) = "AddFixup";
            inst fn AddFixup_XmlSerializationReader_Fixup1(fixup: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReader_Fixup>) = "AddFixup";
            inst fn AddReadCallback(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, read: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReadCallback>);
            inst fn AddTarget(id: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>);
            inst fn CreateReadOnlyCollectionException(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            inst fn CreateUnknownConstantException(value: __il::Gc<__il::Il2CppString>, enumType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            inst fn CreateUnknownNodeException() -> __il::Gc<crate::System::Exception>;
            inst fn CreateUnknownTypeException(_cordl_type: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Exception>;
            inst fn CurrentTag() -> __il::Gc<__il::Il2CppString>;
            inst fn EnsureArrayIndex(a: __il::Gc<crate::System::Array>, index: i32, elementType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Array>;
            inst fn EnsureArrayList(list: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn EnsureHashtable(hash: __il::Gc<crate::System::Collections::Hashtable>) -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn GetCallbackInfo(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationReader_WriteCallbackInfo>;
            inst fn GetNullAttr() -> bool;
            inst fn GetTarget(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetXsiType() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            abstract(4) fn InitCallbacks();
            abstract(5) fn InitIDs();
            inst fn Initialize(reader: __il::Gc<crate::System::Xml::XmlReader>, eventSource: __il::Gc<crate::System::Xml::Serialization::XmlSerializer>);
            inst fn IsXmlnsAttribute(name: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn OnUnknownNode(node: __il::Gc<crate::System::Xml::XmlNode>, o: __il::Gc<__il::Il2CppObject>, qnames: __il::Gc<__il::Il2CppString>);
            inst fn ParseWsdlArrayType(attr: __il::Gc<crate::System::Xml::XmlAttribute>);
            inst fn ReadElementQualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn ReadEndElement();
            inst fn ReadList(resultList: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn ReadNull() -> bool;
            inst fn ReadNullableQualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn ReadNullableString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadReferencedElement_0() -> __il::Gc<__il::Il2CppObject> = "ReadReferencedElement";
            inst fn ReadReferencedElement_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ReadReferencedElement";
            inst fn ReadReferencedElements();
            inst fn ReadReferencingElement_ByRefMut0(fixupReference: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppObject> = "ReadReferencingElement";
            inst fn ReadReferencingElement_Il2CppString_Il2CppString_ByRefMut1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, fixupReference: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppObject> = "ReadReferencingElement";
            inst fn ReadReferencingElement_Il2CppString_Il2CppString__cordl_bool_ByRefMut2(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, elementCanBeType: bool, fixupReference: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppObject> = "ReadReferencingElement";
            inst fn ReadSerializable(serializable: __il::Gc<crate::System::Xml::Serialization::IXmlSerializable>) -> __il::Gc<crate::System::Xml::Serialization::IXmlSerializable>;
            inst fn ReadTypedPrimitive_XmlQualifiedName0(_cordl_type: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<__il::Il2CppObject> = "ReadTypedPrimitive";
            inst fn ReadTypedPrimitive__cordl_bool1(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, reportUnknown: bool) -> __il::Gc<__il::Il2CppObject> = "ReadTypedPrimitive";
            inst fn ReadXmlDocument(wrapped: bool) -> __il::Gc<crate::System::Xml::XmlDocument>;
            inst fn ReadXmlNode(wrapped: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn ShrinkArray(a: __il::Gc<crate::System::Array>, length: i32, elementType: __il::Gc<crate::System::Type>, isNullable: bool) -> __il::Gc<crate::System::Array>;
            inst fn TargetReady(id: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn ToXmlQualifiedName(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn UnknownAttribute(o: __il::Gc<__il::Il2CppObject>, attr: __il::Gc<crate::System::Xml::XmlAttribute>, qnames: __il::Gc<__il::Il2CppString>);
            inst fn UnknownElement(o: __il::Gc<__il::Il2CppObject>, elem: __il::Gc<crate::System::Xml::XmlElement>, qnames: __il::Gc<__il::Il2CppString>);
            inst fn UnknownNode_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) = "UnknownNode";
            inst fn UnknownNode_Il2CppString1(o: __il::Gc<__il::Il2CppObject>, qnames: __il::Gc<__il::Il2CppString>) = "UnknownNode";
            inst fn UnreferencedObject(id: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Document() -> __il::Gc<crate::System::Xml::XmlDocument>;
            inst fn get_Reader() -> __il::Gc<crate::System::Xml::XmlReader>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationReader+CollectionFixup")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationReader/CollectionFixup", feature = "System+Xml+Serialization+XmlSerializationReader+CollectionFixup")]
    class XmlSerializationReader_CollectionFixup: __il::Il2CppObject {
        fields {
            pub callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationCollectionFixupCallback>,
            pub collection: __il::Gc<__il::Il2CppObject>,
            pub collectionItems: __il::Gc<__il::Il2CppObject>,
            pub id: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(collection: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationCollectionFixupCallback>, id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(collection: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationCollectionFixupCallback>, id: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Callback() -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationCollectionFixupCallback>;
            inst fn get_Collection() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_CollectionItems() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_CollectionItems(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationReader+CollectionItemFixup")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationReader/CollectionItemFixup", feature = "System+Xml+Serialization+XmlSerializationReader+CollectionItemFixup")]
    class XmlSerializationReader_CollectionItemFixup: __il::Il2CppObject {
        fields {
            pub list: __il::Gc<crate::System::Array>,
            pub index: i32,
            pub id: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(list: __il::Gc<crate::System::Array>, index: i32, id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(list: __il::Gc<crate::System::Array>, index: i32, id: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Collection() -> __il::Gc<crate::System::Array>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Index() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationReader+Fixup")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationReader/Fixup", feature = "System+Xml+Serialization+XmlSerializationReader+Fixup")]
    class XmlSerializationReader_Fixup: __il::Il2CppObject {
        fields {
            pub source: __il::Gc<__il::Il2CppObject>,
            pub ids: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationFixupCallback>,
        }
        methods {
            ctor fn New(o: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationFixupCallback>, count: i32);
            inst fn _ctor(o: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationFixupCallback>, count: i32) = ".ctor";
            inst fn get_Callback() -> __il::Gc<crate::System::Xml::Serialization::XmlSerializationFixupCallback>;
            inst fn get_Ids() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_Source() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationReader+WriteCallbackInfo")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationReader/WriteCallbackInfo", feature = "System+Xml+Serialization+XmlSerializationReader+WriteCallbackInfo")]
    class XmlSerializationReader_WriteCallbackInfo: __il::Il2CppObject {
        fields {
            pub Type: __il::Gc<crate::System::Type>,
            pub TypeName: __il::Gc<__il::Il2CppString>,
            pub TypeNs: __il::Gc<__il::Il2CppString>,
            pub Callback: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReadCallback>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
