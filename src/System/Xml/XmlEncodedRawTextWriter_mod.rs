use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlEncodedRawTextWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlEncodedRawTextWriter", feature = "System+Xml+XmlEncodedRawTextWriter")]
    class XmlEncodedRawTextWriter: crate::System::Xml::XmlRawWriter {
        fields {
            pub useAsync: bool,
            pub bufBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub encoding: __il::Gc<crate::System::Text::Encoding>,
            pub xmlCharType: crate::System::Xml::XmlCharType,
            pub bufPos: i32,
            pub textPos: i32,
            pub contentPos: i32,
            pub cdataPos: i32,
            pub attrEndPos: i32,
            pub bufLen: i32,
            pub writeToNull: bool,
            pub hadDoubleBracket: bool,
            pub inAttributeValue: bool,
            pub bufBytesUsed: i32,
            pub bufChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub encoder: __il::Gc<crate::System::Text::Encoder>,
            pub writer: __il::Gc<crate::System::IO::TextWriter>,
            pub trackTextContent: bool,
            pub inTextContent: bool,
            pub lastMarkPos: i32,
            pub textContentMarks: __il::Gc<__il::Il2CppArray<i32>>,
            pub charEntityFallback: __il::Gc<crate::System::Xml::CharEntityEncoderFallback>,
            pub newLineHandling: crate::System::Xml::NewLineHandling,
            pub closeOutput: bool,
            pub omitXmlDeclaration: bool,
            pub newLineChars: __il::Gc<__il::Il2CppString>,
            pub checkCharacters: bool,
            pub standalone: crate::System::Xml::XmlStandalone,
            pub outputMethod: crate::System::Xml::XmlOutputMethod,
            pub autoXmlDeclaration: bool,
            pub mergeCDataSections: bool,
        }
        methods {
            static fn AmpEntity(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn CarriageReturnEntity(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ChangeTextContentMark(value: bool);
            static fn CharEntity(pDst: __il::Gc<__il::Il2CppObject>, ch: __il::Il2CppChar) -> __il::Gc<__il::Il2CppObject>;
            virtual(28) fn Close();
            inst fn EncodeChar(pSrc: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, pSrcEnd: __il::Gc<__il::Il2CppObject>, pDst: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            inst fn EncodeChars(startOffset: i32, endOffset: i32, writeAllToStream: bool);
            static fn EncodeSurrogate(pSrc: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>, pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(29) fn Flush();
            virtual(60) fn FlushBuffer();
            inst fn FlushEncoder();
            inst fn GrowTextContentMarks();
            static fn GtEntity(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn InvalidXmlChar(ch: i32, pDst: __il::Gc<__il::Il2CppObject>, entitize: bool) -> __il::Gc<__il::Il2CppObject>;
            static fn LineFeedEntity(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn LtEntity(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_Stream_XmlWriterSettings2(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_TextWriter_XmlWriterSettings1(writer: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_XmlWriterSettings0(settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            static fn QuoteEntity(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn RawEndCData(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn RawStartCData(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn RawText_Il2CppObject_Il2CppObject1(pSrcBegin: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>) = "RawText";
            inst fn RawText_Il2CppString0(s: __il::Gc<__il::Il2CppString>) = "RawText";
            virtual(49) fn StartElementContent();
            static fn TabEntity(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ValidateContentChars(chars: __il::Gc<__il::Il2CppString>, propertyName: __il::Gc<__il::Il2CppString>, allowOnlyWhitespace: bool);
            inst fn WriteAttributeTextBlock(pSrc: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            inst fn WriteCDataSection(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            inst fn WriteCommentOrPi(text: __il::Gc<__il::Il2CppString>, stopChar: i32);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            inst fn WriteElementTextBlock(pSrc: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>);
            virtual(13) fn WriteEndAttribute();
            virtual(51) fn WriteEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(57) fn WriteEndNamespaceDeclaration();
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(52) fn WriteFullEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(54) fn WriteNamespaceDeclaration(prefix: __il::Gc<__il::Il2CppString>, namespaceName: __il::Gc<__il::Il2CppString>);
            inst fn WriteNewLine(pDst: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            inst fn WriteRawWithCharChecking(pSrcBegin: __il::Gc<__il::Il2CppObject>, pSrcEnd: __il::Gc<__il::Il2CppObject>);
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
            inst fn _ctor_Stream_XmlWriterSettings2(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            inst fn _ctor_TextWriter_XmlWriterSettings1(writer: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            inst fn _ctor_XmlWriterSettings0(settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            virtual(55) fn get_SupportsNamespaceDeclarationInChunks() -> bool;
        }
    }
}
