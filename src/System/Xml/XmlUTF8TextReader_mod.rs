use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlUTF8TextReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlUTF8TextReader", feature = "System+Xml+XmlUTF8TextReader")]
    class XmlUTF8TextReader: crate::System::Xml::XmlBaseReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
        }
        fields {
            pub prefix: __il::Gc<crate::System::Xml::PrefixHandle>,
            pub localName: __il::Gc<crate::System::Xml::StringHandle>,
            pub rowOffsets: __il::Gc<__il::Il2CppArray<i32>>,
            pub onClose: __il::Gc<crate::System::Xml::OnXmlDictionaryReaderClose>,
            pub buffered: bool,
            pub maxBytesPerRead: i32,
        }
        methods {
            inst fn BreakText(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> i32;
            inst fn BufferElement();
            virtual(52) fn Close();
            inst fn GetPosition(row: __il::ByRefMut<i32>, column: __il::ByRefMut<i32>);
            inst fn HasLineInfo() -> bool;
            inst fn IsNextCharacterNonFFFE(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool;
            inst fn MoveToInitial(quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>, onClose: __il::Gc<crate::System::Xml::OnXmlDictionaryReaderClose>);
            ctor fn New();
            virtual(50) fn Read() -> bool;
            inst fn ReadAttributeText(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, offsetMax: i32) -> i32;
            inst fn ReadAttributes();
            inst fn ReadCData();
            inst fn ReadCharRef() -> i32;
            inst fn ReadComment();
            inst fn ReadDeclaration();
            inst fn ReadEndElement();
            inst fn ReadEscapedText();
            inst fn ReadNonFFFE();
            inst fn ReadQualifiedName(prefix: __il::Gc<crate::System::Xml::PrefixHandle>, localName: __il::Gc<crate::System::Xml::StringHandle>);
            inst fn ReadStartElement();
            inst fn ReadTextAndWatchForInvalidCharacters(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, offsetMax: i32) -> i32;
            inst fn ReadText_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, offsetMax: i32) -> i32 = "ReadText";
            inst fn ReadText__cordl_bool1(hasLeadingByteOf0xEF: bool) = "ReadText";
            inst fn ReadWhitespace_0() = "ReadWhitespace";
            inst fn ReadWhitespace_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, offsetMax: i32) -> i32 = "ReadWhitespace";
            inst fn SetInput(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>, onClose: __il::Gc<crate::System::Xml::OnXmlDictionaryReaderClose>);
            inst fn SkipWhitespace();
            inst fn VerifyNCName(s: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
        }
    }
}
