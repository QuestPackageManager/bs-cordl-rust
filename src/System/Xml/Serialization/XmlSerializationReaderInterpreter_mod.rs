use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationReaderInterpreter")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationReaderInterpreter", feature = "System+Xml+Serialization+XmlSerializationReaderInterpreter")]
    class XmlSerializationReaderInterpreter: crate::System::Xml::Serialization::XmlSerializationReader {
        fields {
            pub _typeMap: __il::Gc<crate::System::Xml::Serialization::XmlMapping>,
            pub _format: crate::System::Xml::Serialization::SerializationFormat,
        }
        types {
            #[cfg(feature = "System+Xml+Serialization+XmlSerializationReaderInterpreter+FixupCallbackInfo")]
            pub FixupCallbackInfo = crate::System::Xml::Serialization::XmlSerializationReaderInterpreter_FixupCallbackInfo;
            #[cfg(feature = "System+Xml+Serialization+XmlSerializationReaderInterpreter+ReaderCallbackInfo")]
            pub ReaderCallbackInfo = crate::System::Xml::Serialization::XmlSerializationReaderInterpreter_ReaderCallbackInfo;
        }
        methods {
            inst fn AddListValue(listType: __il::Gc<crate::System::Xml::Serialization::TypeData>, list: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, index: i32, value: __il::Gc<__il::Il2CppObject>, canCreateInstance: bool);
            inst fn CopyEnumerableList(source: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>);
            inst fn CreateInstance_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            static fn CreateInstance__cordl_bool0(_cordl_type: __il::Gc<crate::System::Type>, nonPublic: bool) -> __il::Gc<__il::Il2CppObject> = "CreateInstance";
            inst fn CreateList(listType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn FillList(list: __il::Gc<__il::Il2CppObject>, items: __il::Gc<__il::Il2CppObject>);
            inst fn FixupMembers(map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, obfixup: __il::Gc<__il::Il2CppObject>, isValueList: bool);
            inst fn GetEnumValue(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, val: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetMemberValue(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetValueFromXmlString(value: __il::Gc<__il::Il2CppString>, typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn InitCallbacks();
            virtual(5) fn InitIDs();
            inst fn InitializeList(listType: __il::Gc<crate::System::Xml::Serialization::TypeData>) -> __il::Gc<__il::Il2CppObject>;
            inst fn IsReadOnly(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>, memType: __il::Gc<crate::System::Xml::Serialization::TypeData>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool) -> bool;
            ctor fn New(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlMapping>);
            virtual(10) fn ProcessUnknownAttribute(target: __il::Gc<__il::Il2CppObject>);
            virtual(11) fn ProcessUnknownElement(target: __il::Gc<__il::Il2CppObject>);
            inst fn ReadAttributeMembers(map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool);
            virtual(8) fn ReadClassInstance(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, isNullable: bool, checkType: bool) -> __il::Gc<__il::Il2CppObject>;
            virtual(9) fn ReadClassInstanceMembers(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>);
            inst fn ReadEncodedObject(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadEnumElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, isNullable: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadListElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, isNullable: bool, list: __il::Gc<__il::Il2CppObject>, canCreateInstance: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadListString(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, values: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadMembers(map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool, readBySoapOrder: bool);
            virtual(6) fn ReadMessage(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlMembersMapping>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ReadObject(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, isNullable: bool, checkType: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadObjectElement(elem: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadPrimitiveElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, isNullable: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadPrimitiveValue(elem: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadRoot_0() -> __il::Gc<__il::Il2CppObject> = "ReadRoot";
            inst fn ReadRoot_XmlTypeMapping1(rootMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>) -> __il::Gc<__il::Il2CppObject> = "ReadRoot";
            inst fn ReadXmlNode(_cordl_type: __il::Gc<crate::System::Xml::Serialization::TypeData>, wrapped: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadXmlNodeElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, isNullable: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadXmlSerializableElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, isNullable: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn SetListMembersDefaults(map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool);
            inst fn SetMemberValue(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>, ob: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, isValueList: bool);
            inst fn SetMemberValueFromAttr(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>, ob: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, isValueList: bool);
            inst fn _ctor(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlMapping>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Xml+Serialization+XmlSerializationReaderInterpreter+FixupCallbackInfo"
)]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationReaderInterpreter/FixupCallbackInfo", feature = "System+Xml+Serialization+XmlSerializationReaderInterpreter+FixupCallbackInfo")]
    class XmlSerializationReaderInterpreter_FixupCallbackInfo: __il::Il2CppObject {
        fields {
            pub _sri: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReaderInterpreter>,
            pub _map: __il::Gc<crate::System::Xml::Serialization::ClassMap>,
            pub _isValueList: bool,
        }
        methods {
            inst fn FixupMembers(fixup: __il::Gc<__il::Il2CppObject>);
            ctor fn New(sri: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReaderInterpreter>, map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, isValueList: bool);
            inst fn _ctor(sri: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReaderInterpreter>, map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, isValueList: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Xml+Serialization+XmlSerializationReaderInterpreter+ReaderCallbackInfo"
)]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationReaderInterpreter/ReaderCallbackInfo", feature = "System+Xml+Serialization+XmlSerializationReaderInterpreter+ReaderCallbackInfo")]
    class XmlSerializationReaderInterpreter_ReaderCallbackInfo: __il::Il2CppObject {
        fields {
            pub _sri: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReaderInterpreter>,
            pub _typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>,
        }
        methods {
            ctor fn New(sri: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReaderInterpreter>, typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>);
            inst fn ReadObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(sri: __il::Gc<crate::System::Xml::Serialization::XmlSerializationReaderInterpreter>, typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>) = ".ctor";
        }
    }
}
