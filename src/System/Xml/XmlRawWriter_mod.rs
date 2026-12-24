use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlRawWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlRawWriter", feature = "System+Xml+XmlRawWriter")]
    class XmlRawWriter: crate::System::Xml::XmlWriter, contract = XmlRawWriter_Methods {
        fields {
            pub base64Encoder: __il::Gc<crate::System::Xml::XmlRawWriterBase64Encoder>,
            pub resolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>,
        }
        methods {
            virtual(59) fn Close(currentState: crate::System::Xml::WriteState);
            virtual(30) fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(50) fn OnRootElement(conformanceLevel: crate::System::Xml::ConformanceLevel);
            abstract(49) fn StartElementContent();
            virtual(43) fn WriteAttributes(reader: __il::Gc<crate::System::Xml::XmlReader>, defattr: bool);
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(58) fn WriteEndBase64();
            virtual(7) fn WriteEndDocument();
            virtual(10) fn WriteEndElement_0() = "WriteEndElement";
            abstract(51) fn WriteEndElement_Il2CppString_Il2CppString_Il2CppString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteEndElement";
            virtual(57) fn WriteEndNamespaceDeclaration();
            virtual(11) fn WriteFullEndElement_0() = "WriteFullEndElement";
            virtual(52) fn WriteFullEndElement_Il2CppString_Il2CppString_Il2CppString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteFullEndElement";
            abstract(54) fn WriteNamespaceDeclaration(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(44) fn WriteNode(reader: __il::Gc<crate::System::Xml::XmlReader>, defattr: bool);
            virtual(53) fn WriteQualifiedName_Il2CppString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteQualifiedName";
            virtual(33) fn WriteQualifiedName_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteQualifiedName";
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(5) fn WriteStartDocument_0() = "WriteStartDocument";
            virtual(6) fn WriteStartDocument__cordl_bool1(standalone: bool) = "WriteStartDocument";
            virtual(56) fn WriteStartNamespaceDeclaration(prefix: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            virtual(34) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(35) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            virtual(48) fn WriteXmlDeclaration_Il2CppString1(xmldecl: __il::Gc<__il::Il2CppString>) = "WriteXmlDeclaration";
            virtual(47) fn WriteXmlDeclaration_XmlStandalone0(standalone: crate::System::Xml::XmlStandalone) = "WriteXmlDeclaration";
            inst fn _ctor() = ".ctor";
            virtual(55) fn get_SupportsNamespaceDeclarationInChunks() -> bool;
            virtual(27) fn get_WriteState() -> crate::System::Xml::WriteState;
            virtual(32) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(31) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
            virtual(46) fn set_NamespaceResolver(value: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>);
        }
    }
}
