use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlAutoDetectWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlAutoDetectWriter", feature = "System+Xml+XmlAutoDetectWriter")]
    class XmlAutoDetectWriter: crate::System::Xml::XmlRawWriter {
        fields {
            pub wrapped: __il::Gc<crate::System::Xml::XmlRawWriter>,
            pub onRemove: __il::Gc<crate::System::Xml::OnRemoveWriter>,
            pub writerSettings: __il::Gc<crate::System::Xml::XmlWriterSettings>,
            pub eventCache: __il::Gc<crate::System::Xml::XmlEventCache>,
            pub textWriter: __il::Gc<crate::System::IO::TextWriter>,
            pub strm: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(28) fn Close();
            inst fn CreateWrappedWriter(outMethod: crate::System::Xml::XmlOutputMethod);
            inst fn EnsureWrappedWriter(outMethod: crate::System::Xml::XmlOutputMethod);
            virtual(29) fn Flush();
            static fn IsHtmlTag(tagName: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_Stream_XmlWriterSettings2(strm: __il::Gc<crate::System::IO::Stream>, writerSettings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_TextWriter_XmlWriterSettings1(textWriter: __il::Gc<crate::System::IO::TextWriter>, writerSettings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_XmlWriterSettings0(writerSettings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            virtual(49) fn StartElementContent();
            inst fn TextBlockCreatesWriter(textBlock: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(26) fn WriteBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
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
            virtual(37) fn WriteValue_DateTime3(value: crate::System::DateTime) = "WriteValue";
            virtual(40) fn WriteValue_Decimal6(value: crate::System::Decimal) = "WriteValue";
            virtual(34) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(35) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(36) fn WriteValue__cordl_bool2(value: bool) = "WriteValue";
            virtual(39) fn WriteValue_f32_5(value: f32) = "WriteValue";
            virtual(38) fn WriteValue_f64_4(value: f64) = "WriteValue";
            virtual(41) fn WriteValue_i32_7(value: i32) = "WriteValue";
            virtual(42) fn WriteValue_i64_8(value: i64) = "WriteValue";
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            virtual(48) fn WriteXmlDeclaration_Il2CppString1(xmldecl: __il::Gc<__il::Il2CppString>) = "WriteXmlDeclaration";
            virtual(47) fn WriteXmlDeclaration_XmlStandalone0(standalone: crate::System::Xml::XmlStandalone) = "WriteXmlDeclaration";
            inst fn _ctor_Stream_XmlWriterSettings2(strm: __il::Gc<crate::System::IO::Stream>, writerSettings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            inst fn _ctor_TextWriter_XmlWriterSettings1(textWriter: __il::Gc<crate::System::IO::TextWriter>, writerSettings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            inst fn _ctor_XmlWriterSettings0(writerSettings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            virtual(55) fn get_SupportsNamespaceDeclarationInChunks() -> bool;
            virtual(46) fn set_NamespaceResolver(value: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>);
        }
    }
}
