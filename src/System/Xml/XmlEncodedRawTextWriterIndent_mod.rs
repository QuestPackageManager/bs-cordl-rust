use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlEncodedRawTextWriterIndent")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlEncodedRawTextWriterIndent", feature = "System+Xml+XmlEncodedRawTextWriterIndent")]
    class XmlEncodedRawTextWriterIndent: crate::System::Xml::XmlEncodedRawTextWriter {
        fields {
            pub indentLevel: i32,
            pub newLineOnAttributes: bool,
            pub indentChars: __il::Gc<__il::Il2CppString>,
            pub mixedContent: bool,
            pub mixedContentStack: __il::Gc<crate::System::Xml::BitStack>,
            pub conformanceLevel: crate::System::Xml::ConformanceLevel,
        }
        methods {
            inst fn Init(settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_Stream1(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_TextWriter0(writer: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            virtual(50) fn OnRootElement(currentConformanceLevel: crate::System::Xml::ConformanceLevel);
            virtual(49) fn StartElementContent();
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(51) fn WriteEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(52) fn WriteFullEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn WriteIndent();
            virtual(16) fn WriteProcessingInstruction(target: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Stream1(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            inst fn _ctor_TextWriter0(writer: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
        }
    }
}
