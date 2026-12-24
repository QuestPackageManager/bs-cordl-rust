use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlUTF8NodeWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlUTF8NodeWriter", feature = "System+Xml+XmlUTF8NodeWriter")]
    class XmlUTF8NodeWriter: crate::System::Xml::XmlStreamNodeWriter {
        fields {
            pub entityChars: __il::Gc<__il::Il2CppArray<u8>>,
            pub isEscapedAttributeChar: __il::Gc<__il::Il2CppArray<bool>>,
            pub isEscapedElementChar: __il::Gc<__il::Il2CppArray<bool>>,
            pub inAttribute: bool,
            pub encoding: __il::Gc<crate::System::Text::Encoding>,
            pub chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        }
        methods {
            inst fn GetCharBuffer(charCount: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn GetCharEntityBuffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn InternalWriteBase64Text(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            ctor fn New_0();
            ctor fn New_Il2CppArray_Il2CppArray1(isEscapedAttributeChar: __il::Gc<__il::Il2CppArray<bool>>, isEscapedElementChar: __il::Gc<__il::Il2CppArray<bool>>);
            inst fn SetOutput(stream: __il::Gc<crate::System::IO::Stream>, ownsStream: bool, encoding: __il::Gc<crate::System::Text::Encoding>);
            inst fn ToBase16(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, value: u32) -> i32;
            inst fn UnsafeWriteEscapedText(chars: __il::Gc<__il::Il2CppObject>, count: i32);
            inst fn WriteAmpersandCharEntity();
            inst fn WriteApostropheCharEntity();
            virtual(45) fn WriteBase64Text(trailBytes: __il::Gc<__il::Il2CppArray<u8>>, trailByteCount: i32, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(33) fn WriteBoolText(value: bool);
            virtual(8) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(22) fn WriteCharEntity(ch: i32);
            virtual(7) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(38) fn WriteDateTimeText(value: crate::System::DateTime);
            virtual(37) fn WriteDecimalText(value: crate::System::Decimal);
            virtual(6) fn WriteDeclaration();
            virtual(36) fn WriteDoubleText(value: f64);
            virtual(21) fn WriteEndAttribute();
            inst fn WriteEndComment();
            virtual(14) fn WriteEndElement_Il2CppArray_i32_i32_Il2CppArray_i32_i32_1(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32, localNameBuffer: __il::Gc<__il::Il2CppArray<u8>>, localNameOffset: i32, localNameLength: i32) = "WriteEndElement";
            virtual(13) fn WriteEndElement_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteEndElement";
            virtual(44) fn WriteEndListText();
            virtual(12) fn WriteEndStartElement(isEmpty: bool);
            virtual(25) fn WriteEscapedText_Il2CppArray_i32_i32_2(s: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteEscapedText";
            virtual(26) fn WriteEscapedText_Il2CppArray_i32_i32_3(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "WriteEscapedText";
            virtual(23) fn WriteEscapedText_Il2CppString1(s: __il::Gc<__il::Il2CppString>) = "WriteEscapedText";
            virtual(24) fn WriteEscapedText_XmlDictionaryString0(s: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteEscapedText";
            virtual(35) fn WriteFloatText(value: f32);
            inst fn WriteGreaterThanCharEntity();
            virtual(41) fn WriteGuidText(value: crate::System::Guid);
            inst fn WriteHexCharEntity(ch: i32);
            virtual(31) fn WriteInt32Text(value: i32);
            virtual(32) fn WriteInt64Text(value: i64);
            inst fn WriteLessThanCharEntity();
            virtual(43) fn WriteListSeparator();
            inst fn WriteLocalName_Il2CppArray_i32_i32_1(localNameBuffer: __il::Gc<__il::Il2CppArray<u8>>, localNameOffset: i32, localNameLength: i32) = "WriteLocalName";
            inst fn WriteLocalName_Il2CppString0(localName: __il::Gc<__il::Il2CppString>) = "WriteLocalName";
            inst fn WritePrefix_Il2CppArray_i32_i32_1(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32) = "WritePrefix";
            inst fn WritePrefix_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>) = "WritePrefix";
            virtual(46) fn WriteQualifiedName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn WriteQuoteCharEntity();
            virtual(19) fn WriteStartAttribute_Il2CppArray_i32_i32_Il2CppArray_i32_i32_2(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32, localNameBuffer: __il::Gc<__il::Il2CppArray<u8>>, localNameOffset: i32, localNameLength: i32) = "WriteStartAttribute";
            virtual(18) fn WriteStartAttribute_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteStartAttribute";
            virtual(20) fn WriteStartAttribute_Il2CppString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartAttribute";
            inst fn WriteStartComment();
            virtual(10) fn WriteStartElement_Il2CppArray_i32_i32_Il2CppArray_i32_i32_2(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32, localNameBuffer: __il::Gc<__il::Il2CppArray<u8>>, localNameOffset: i32, localNameLength: i32) = "WriteStartElement";
            virtual(9) fn WriteStartElement_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            virtual(11) fn WriteStartElement_Il2CppString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartElement";
            virtual(42) fn WriteStartListText();
            inst fn WriteStartXmlnsAttribute();
            virtual(30) fn WriteText_Il2CppArray_i32_i32_1(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "WriteText";
            virtual(29) fn WriteText_Il2CppArray_i32_i32_2(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteText";
            virtual(27) fn WriteText_Il2CppString3(value: __il::Gc<__il::Il2CppString>) = "WriteText";
            virtual(28) fn WriteText_XmlDictionaryString4(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteText";
            inst fn WriteText_i32_0(ch: i32) = "WriteText";
            virtual(40) fn WriteTimeSpanText(value: crate::System::TimeSpan);
            virtual(34) fn WriteUInt64Text(value: u64);
            virtual(39) fn WriteUniqueIdText(value: __il::Gc<crate::System::Xml::UniqueId>);
            virtual(16) fn WriteXmlnsAttribute_Il2CppArray_i32_i32_Il2CppArray_i32_i32_2(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32, nsBuffer: __il::Gc<__il::Il2CppArray<u8>>, nsOffset: i32, nsLength: i32) = "WriteXmlnsAttribute";
            virtual(15) fn WriteXmlnsAttribute_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteXmlnsAttribute";
            virtual(17) fn WriteXmlnsAttribute_Il2CppString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteXmlnsAttribute";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray1(isEscapedAttributeChar: __il::Gc<__il::Il2CppArray<bool>>, isEscapedElementChar: __il::Gc<__il::Il2CppArray<bool>>) = ".ctor";
        }
    }
}
