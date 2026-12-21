use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatWriterInterpreter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatWriterInterpreter", feature = "System+Runtime+Serialization+XmlFormatWriterInterpreter")]
    class XmlFormatWriterInterpreter: __il::Il2CppObject {
        fields {
            pub classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>,
            pub collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>,
            pub writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>,
            pub obj: __il::Gc<__il::Il2CppObject>,
            pub ctx: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>,
            pub dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>,
            pub objLocal: __il::Gc<__il::Il2CppObject>,
            pub contractNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub childElementNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub typeIndex: i32,
            pub childElementIndex: i32,
        }
        methods {
            inst fn CheckIfConflictingMembersHaveDifferentTypes(member: __il::Gc<crate::System::Runtime::Serialization::DataMember>) -> bool;
            inst fn CheckIfMemberHasConflict(member: __il::Gc<crate::System::Runtime::Serialization::DataMember>, classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, derivedMostClassContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> bool;
            inst fn GetDefaultValue(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn InitArgs(objType: __il::Gc<crate::System::Type>);
            inst fn InvokeOnSerialized(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, objSerialized: __il::Gc<__il::Il2CppObject>, ctx: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn InvokeOnSerializing(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, objSerialized: __il::Gc<__il::Il2CppObject>, ctx: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn IsDefaultValue(_cordl_type: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn LoadMemberValue(member: __il::Gc<crate::System::Runtime::Serialization::DataMember>) -> __il::Gc<__il::Il2CppObject>;
            inst fn NeedsPrefix(_cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool;
            ctor fn New_ClassDataContract0(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            ctor fn New_CollectionDataContract1(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            inst fn TryWritePrimitive(_cordl_type: __il::Gc<crate::System::Type>, value: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, arrayItemIndex: crate::System::Nullable_1<i32>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, nameIndex: i32) -> bool;
            inst fn TryWritePrimitiveArray(_cordl_type: __il::Gc<crate::System::Type>, itemType: __il::Gc<crate::System::Type>, value: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool;
            inst fn UnwrapNullableObject(memberValue: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>, memberType: __il::ByRefMut<__il::Gc<crate::System::Type>>, isNull: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppObject>;
            inst fn WriteClass(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            inst fn WriteCollection(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            inst fn WriteCollectionToXml(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>, collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            inst fn WriteEndElement();
            inst fn WriteMembers(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, extensionData: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>, derivedMostClassContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> i32;
            inst fn WriteStartElement(_cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceLocal: __il::Gc<crate::System::Xml::XmlDictionaryString>, nameLocal: __il::Gc<crate::System::Xml::XmlDictionaryString>, nameIndex: i32);
            inst fn WriteToXml(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>, dataContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            inst fn WriteValue(memberType: __il::Gc<crate::System::Type>, memberValue: __il::Gc<__il::Il2CppObject>, writeXsiType: bool);
            inst fn _WriteCollection_b__24_0() -> __il::Gc<__il::Il2CppObject> = "<WriteCollection>b__24_0";
            inst fn _ctor_ClassDataContract0(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) = ".ctor";
            inst fn _ctor_CollectionDataContract1(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>) = ".ctor";
            inst fn get_classDataContract() -> __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>;
            inst fn get_collectionDataContract() -> __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>;
        }
    }
}
