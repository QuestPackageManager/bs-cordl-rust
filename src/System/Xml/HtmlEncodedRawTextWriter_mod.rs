use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+HtmlEncodedRawTextWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "HtmlEncodedRawTextWriter", feature = "System+Xml+HtmlEncodedRawTextWriter")]
    class HtmlEncodedRawTextWriter: crate::System::Xml::XmlEncodedRawTextWriter {
        fields {
            pub elementScope: __il::Gc<crate::System::Xml::ByteStack>,
            pub currentElementProperties: crate::System::Xml::ElementProperties,
            pub currentAttributeProperties: crate::System::Xml::AttributeProperties,
            pub endsWithAmpersand: bool,
            pub uriEscapingBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub mediaType: __il::Gc<__il::Il2CppString>,
            pub doNotEscapeUriAttributes: bool,
        }
        methods {
            inst fn Init(settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_Stream1(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_TextWriter0(writer: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            inst fn OutputRestAmps();
            virtual(49) fn StartElementContent();
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(13) fn WriteEndAttribute();
            virtual(51) fn WriteEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(52) fn WriteFullEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn WriteHtmlAttributeText(pSrc: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>);
            inst fn WriteHtmlAttributeTextBlock(pSrc: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>);
            inst fn WriteHtmlElementTextBlock(pSrc: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>);
            inst fn WriteMetaElement();
            virtual(16) fn WriteProcessingInstruction(target: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            inst fn WriteUriAttributeText(pSrc: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>);
            virtual(48) fn WriteXmlDeclaration_Il2CppString1(xmldecl: __il::Gc<__il::Il2CppString>) = "WriteXmlDeclaration";
            virtual(47) fn WriteXmlDeclaration_XmlStandalone0(standalone: crate::System::Xml::XmlStandalone) = "WriteXmlDeclaration";
            inst fn _ctor_Stream1(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            inst fn _ctor_TextWriter0(writer: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
        }
    }
}
