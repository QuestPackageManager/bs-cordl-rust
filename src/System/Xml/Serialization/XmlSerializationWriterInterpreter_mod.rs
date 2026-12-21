use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationWriterInterpreter")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationWriterInterpreter", feature = "System+Xml+Serialization+XmlSerializationWriterInterpreter")]
    class XmlSerializationWriterInterpreter: crate::System::Xml::Serialization::XmlSerializationWriter {
        fields {
            pub _typeMap: __il::Gc<crate::System::Xml::Serialization::XmlMapping>,
            pub _format: crate::System::Xml::Serialization::SerializationFormat,
        }
        types {
            #[cfg(feature = "System+Xml+Serialization+XmlSerializationWriterInterpreter+CallbackInfo")]
            pub CallbackInfo = crate::System::Xml::Serialization::XmlSerializationWriterInterpreter_CallbackInfo;
        }
        methods {
            inst fn GetEnumXmlValue(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetListCount(listType: __il::Gc<crate::System::Xml::Serialization::TypeData>, ob: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn GetMemberValue(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetStringValue(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, _cordl_type: __il::Gc<crate::System::Xml::Serialization::TypeData>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn ImplicitConvert(obj: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn InitCallbacks();
            inst fn MemberHasValue(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool) -> bool;
            ctor fn New(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlMapping>);
            inst fn WriteAnyElementContent(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberAnyElement>, memberValue: __il::Gc<__il::Il2CppObject>);
            inst fn WriteAttributeMembers(map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool);
            inst fn WriteElementMembers(map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool);
            virtual(12) fn WriteEnumElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>, element: __il::Gc<__il::Il2CppString>, namesp: __il::Gc<__il::Il2CppString>);
            inst fn WriteListContent(container: __il::Gc<__il::Il2CppObject>, listType: __il::Gc<crate::System::Xml::Serialization::TypeData>, map: __il::Gc<crate::System::Xml::Serialization::ListMap>, ob: __il::Gc<__il::Il2CppObject>, targetString: __il::Gc<crate::System::Text::StringBuilder>);
            virtual(10) fn WriteListElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>, element: __il::Gc<__il::Il2CppString>, namesp: __il::Gc<__il::Il2CppString>);
            inst fn WriteMemberElement(elem: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo>, memberValue: __il::Gc<__il::Il2CppObject>);
            inst fn WriteMembers(map: __il::Gc<crate::System::Xml::Serialization::ClassMap>, ob: __il::Gc<__il::Il2CppObject>, isValueList: bool);
            virtual(6) fn WriteMessage(membersMap: __il::Gc<crate::System::Xml::Serialization::XmlMembersMapping>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            virtual(5) fn WriteObject(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>, element: __il::Gc<__il::Il2CppString>, namesp: __il::Gc<__il::Il2CppString>, isNullable: bool, needType: bool, writeWrappingElem: bool);
            virtual(7) fn WriteObjectElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>, element: __il::Gc<__il::Il2CppString>, namesp: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteObjectElementAttributes(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>);
            virtual(9) fn WriteObjectElementElements(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>);
            virtual(11) fn WritePrimitiveElement(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, ob: __il::Gc<__il::Il2CppObject>, element: __il::Gc<__il::Il2CppString>, namesp: __il::Gc<__il::Il2CppString>);
            inst fn WritePrimitiveValueEncoded(memberValue: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, xsiType: __il::Gc<crate::System::Xml::XmlQualifiedName>, mappedType: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, wrapped: bool, isNullable: bool);
            inst fn WritePrimitiveValueLiteral(memberValue: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, mappedType: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, wrapped: bool, isNullable: bool);
            inst fn WriteRoot(ob: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(typeMap: __il::Gc<crate::System::Xml::Serialization::XmlMapping>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Xml+Serialization+XmlSerializationWriterInterpreter+CallbackInfo"
)]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationWriterInterpreter/CallbackInfo", feature = "System+Xml+Serialization+XmlSerializationWriterInterpreter+CallbackInfo")]
    class XmlSerializationWriterInterpreter_CallbackInfo: __il::Il2CppObject {
        fields {
            pub _swi: __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriterInterpreter>,
            pub _typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>,
        }
        methods {
            ctor fn New(swi: __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriterInterpreter>, typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>);
            inst fn WriteEnum(ob: __il::Gc<__il::Il2CppObject>);
            inst fn WriteObject(ob: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(swi: __il::Gc<crate::System::Xml::Serialization::XmlSerializationWriterInterpreter>, typeMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>) = ".ctor";
        }
    }
}
