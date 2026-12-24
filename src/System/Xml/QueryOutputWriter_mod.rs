use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+QueryOutputWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "QueryOutputWriter", feature = "System+Xml+QueryOutputWriter")]
    class QueryOutputWriter: crate::System::Xml::XmlRawWriter {
        fields {
            pub wrapped: __il::Gc<crate::System::Xml::XmlRawWriter>,
            pub inCDataSection: bool,
            pub lookupCDataElems: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, i32>>,
            pub bitsCData: __il::Gc<crate::System::Xml::BitStack>,
            pub qnameCData: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub outputDocType: bool,
            pub checkWellFormedDoc: bool,
            pub hasDocElem: bool,
            pub inAttr: bool,
            pub systemId: __il::Gc<__il::Il2CppString>,
            pub publicId: __il::Gc<__il::Il2CppString>,
            pub depth: i32,
        }
        methods {
            virtual(28) fn Close();
            inst fn EndCDataSection();
            virtual(29) fn Flush();
            ctor fn New(writer: __il::Gc<crate::System::Xml::XmlRawWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            inst fn StartCDataSection() -> bool;
            virtual(49) fn StartElementContent();
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(13) fn WriteEndAttribute();
            virtual(51) fn WriteEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(57) fn WriteEndNamespaceDeclaration();
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(52) fn WriteFullEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(54) fn WriteNamespaceDeclaration(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(56) fn WriteStartNamespaceDeclaration(prefix: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            virtual(48) fn WriteXmlDeclaration_Il2CppString1(xmldecl: __il::Gc<__il::Il2CppString>) = "WriteXmlDeclaration";
            virtual(47) fn WriteXmlDeclaration_XmlStandalone0(standalone: crate::System::Xml::XmlStandalone) = "WriteXmlDeclaration";
            inst fn _ctor(writer: __il::Gc<crate::System::Xml::XmlRawWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            virtual(55) fn get_SupportsNamespaceDeclarationInChunks() -> bool;
            virtual(46) fn set_NamespaceResolver(value: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>);
        }
    }
}
