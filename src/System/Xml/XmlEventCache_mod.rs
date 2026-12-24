use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlEventCache")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlEventCache", feature = "System+Xml+XmlEventCache")]
    class XmlEventCache: crate::System::Xml::XmlRawWriter {
        fields {
            pub pages: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<crate::System::Xml::XmlEventCache_XmlEvent>>>>,
            pub pageCurr: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlEventCache_XmlEvent>>,
            pub pageSize: i32,
            pub hasRootNode: bool,
            pub singleText: crate::System::Xml::Xsl::Runtime::StringConcat,
            pub baseUri: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlEventCache+XmlEvent")]
            pub XmlEvent = crate::System::Xml::XmlEventCache_XmlEvent;
            #[cfg(feature = "System+Xml+XmlEventCache+XmlEventType")]
            pub XmlEventType = crate::System::Xml::XmlEventCache_XmlEventType;
        }
        methods {
            inst fn AddEvent_Il2CppObject5(eventType: crate::System::Xml::XmlEventCache_XmlEventType, o: __il::Gc<__il::Il2CppObject>) = "AddEvent";
            inst fn AddEvent_Il2CppString1(eventType: crate::System::Xml::XmlEventCache_XmlEventType, s1: __il::Gc<__il::Il2CppString>) = "AddEvent";
            inst fn AddEvent_Il2CppString_Il2CppString2(eventType: crate::System::Xml::XmlEventCache_XmlEventType, s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>) = "AddEvent";
            inst fn AddEvent_Il2CppString_Il2CppString_Il2CppString3(eventType: crate::System::Xml::XmlEventCache_XmlEventType, s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>, s3: __il::Gc<__il::Il2CppString>) = "AddEvent";
            inst fn AddEvent_Il2CppString_Il2CppString_Il2CppString_Il2CppObject4(eventType: crate::System::Xml::XmlEventCache_XmlEventType, s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>, s3: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>) = "AddEvent";
            inst fn AddEvent_XmlEventCache_XmlEventType0(eventType: crate::System::Xml::XmlEventCache_XmlEventType) = "AddEvent";
            virtual(28) fn Close();
            virtual(45) fn Dispose(disposing: bool);
            inst fn EndEvents();
            inst fn EventsToWriter(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(29) fn Flush();
            ctor fn New(baseUri: __il::Gc<__il::Il2CppString>, hasRootNode: bool);
            inst fn NewEvent() -> i32;
            virtual(49) fn StartElementContent();
            static fn ToBytes(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(26) fn WriteBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(13) fn WriteEndAttribute();
            virtual(58) fn WriteEndBase64();
            virtual(51) fn WriteEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(52) fn WriteFullEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(54) fn WriteNamespaceDeclaration(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            virtual(34) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(35) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            virtual(48) fn WriteXmlDeclaration_Il2CppString1(xmldecl: __il::Gc<__il::Il2CppString>) = "WriteXmlDeclaration";
            virtual(47) fn WriteXmlDeclaration_XmlStandalone0(standalone: crate::System::Xml::XmlStandalone) = "WriteXmlDeclaration";
            inst fn _ctor(baseUri: __il::Gc<__il::Il2CppString>, hasRootNode: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlEventCache+XmlEvent")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlEventCache/XmlEvent", feature = "System+Xml+XmlEventCache+XmlEvent")]
    struct XmlEventCache_XmlEvent {
        fields {
            pub eventType: crate::System::Xml::XmlEventCache_XmlEventType,
            pub s1: __il::Gc<__il::Il2CppString>,
            pub s2: __il::Gc<__il::Il2CppString>,
            pub s3: __il::Gc<__il::Il2CppString>,
            pub o: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn InitEvent_Il2CppObject5(eventType: crate::System::Xml::XmlEventCache_XmlEventType, o: __il::Gc<__il::Il2CppObject>) = "InitEvent";
            inst fn InitEvent_Il2CppString1(eventType: crate::System::Xml::XmlEventCache_XmlEventType, s1: __il::Gc<__il::Il2CppString>) = "InitEvent";
            inst fn InitEvent_Il2CppString_Il2CppString2(eventType: crate::System::Xml::XmlEventCache_XmlEventType, s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>) = "InitEvent";
            inst fn InitEvent_Il2CppString_Il2CppString_Il2CppString3(eventType: crate::System::Xml::XmlEventCache_XmlEventType, s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>, s3: __il::Gc<__il::Il2CppString>) = "InitEvent";
            inst fn InitEvent_Il2CppString_Il2CppString_Il2CppString_Il2CppObject4(eventType: crate::System::Xml::XmlEventCache_XmlEventType, s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>, s3: __il::Gc<__il::Il2CppString>, o: __il::Gc<__il::Il2CppObject>) = "InitEvent";
            inst fn InitEvent_XmlEventCache_XmlEventType0(eventType: crate::System::Xml::XmlEventCache_XmlEventType) = "InitEvent";
            inst fn get_EventType() -> crate::System::Xml::XmlEventCache_XmlEventType;
            inst fn get_Object() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_String1() -> __il::Gc<__il::Il2CppString>;
            inst fn get_String2() -> __il::Gc<__il::Il2CppString>;
            inst fn get_String3() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlEventCache+XmlEventType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlEventCache/XmlEventType")]
    enum XmlEventCache_XmlEventType: i32 {
        Base64 = 14i32,
        BinHex = 15i32,
        CData = 5i32,
        CharEnt = 12i32,
        Close = 23i32,
        Comment = 6i32,
        Dispose = 25i32,
        DocType = 1i32,
        EndAttr = 4i32,
        EndBase64 = 22i32,
        EndElem = 19i32,
        EntRef = 11i32,
        Flush = 24i32,
        FullEndElem = 20i32,
        Nmsp = 21i32,
        PI = 7i32,
        Raw = 10i32,
        StartAttr = 3i32,
        StartContent = 18i32,
        StartElem = 2i32,
        String = 9i32,
        SurrCharEnt = 13i32,
        Unknown = 0i32,
        Whitespace = 8i32,
        XmlDecl1 = 16i32,
        XmlDecl2 = 17i32,
    }
}
