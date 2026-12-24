use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryNodeWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryNodeWriter", feature = "System+Xml+XmlBinaryNodeWriter")]
    class XmlBinaryNodeWriter: crate::System::Xml::XmlStreamNodeWriter {
        fields {
            pub dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>,
            pub session: __il::Gc<crate::System::Xml::XmlBinaryWriterSession>,
            pub inAttribute: bool,
            pub inList: bool,
            pub wroteAttributeValue: bool,
            pub attributeValue: crate::System::Xml::XmlBinaryNodeWriter_AttributeValue,
            pub textNodeOffset: i32,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBinaryNodeWriter+AttributeValue")]
            pub AttributeValue = crate::System::Xml::XmlBinaryNodeWriter_AttributeValue;
        }
        methods {
            virtual(5) fn Close();
            virtual(47) fn FlushBuffer();
            inst fn GetTextNodeBuffer(_cordl_size: i32, offset: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn SetOutput(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, session: __il::Gc<crate::System::Xml::XmlBinaryWriterSession>, ownsStream: bool);
            inst fn TryGetKey(s: __il::Gc<crate::System::Xml::XmlDictionaryString>, key: __il::ByRefMut<i32>) -> bool;
            inst fn UnsafeWriteArray_Il2CppObject1(array: __il::Gc<__il::Il2CppObject>, byteCount: i32) = "UnsafeWriteArray";
            inst fn UnsafeWriteArray_XmlBinaryNodeType_Il2CppObject_Il2CppObject0(nodeType: crate::System::Xml::XmlBinaryNodeType, count: i32, array: __il::Gc<__il::Il2CppObject>, arrayMax: __il::Gc<__il::Il2CppObject>) = "UnsafeWriteArray";
            inst fn UnsafeWriteName(chars: __il::Gc<__il::Il2CppObject>, charCount: i32);
            inst fn UnsafeWriteText(chars: __il::Gc<__il::Il2CppObject>, charCount: i32);
            inst fn WriteArrayInfo(nodeType: crate::System::Xml::XmlBinaryNodeType, count: i32);
            inst fn WriteArrayNode();
            virtual(45) fn WriteBase64Text(trailBytes: __il::Gc<__il::Il2CppArray<u8>>, trailByteCount: i32, base64Buffer: __il::Gc<__il::Il2CppArray<u8>>, base64Offset: i32, base64Count: i32);
            virtual(33) fn WriteBoolText(value: bool);
            virtual(8) fn WriteCData(value: __il::Gc<__il::Il2CppString>);
            virtual(22) fn WriteCharEntity(ch: i32);
            virtual(7) fn WriteComment(value: __il::Gc<__il::Il2CppString>);
            inst fn WriteDateTimeArray(array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32);
            virtual(38) fn WriteDateTimeText(dt: crate::System::DateTime);
            virtual(37) fn WriteDecimalText(d: crate::System::Decimal);
            virtual(6) fn WriteDeclaration();
            inst fn WriteDictionaryString(s: __il::Gc<crate::System::Xml::XmlDictionaryString>, key: i32);
            virtual(36) fn WriteDoubleText(d: f64);
            inst fn WriteEmptyText();
            virtual(21) fn WriteEndAttribute();
            inst fn WriteEndElement_1() = "WriteEndElement";
            virtual(13) fn WriteEndElement_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteEndElement";
            virtual(44) fn WriteEndListText();
            virtual(12) fn WriteEndStartElement(isEmpty: bool);
            virtual(25) fn WriteEscapedText_Il2CppArray_i32_i32_2(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteEscapedText";
            virtual(26) fn WriteEscapedText_Il2CppArray_i32_i32_3(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "WriteEscapedText";
            virtual(23) fn WriteEscapedText_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteEscapedText";
            virtual(24) fn WriteEscapedText_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteEscapedText";
            virtual(35) fn WriteFloatText(f: f32);
            inst fn WriteGuidArray(array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32);
            virtual(41) fn WriteGuidText(guid: crate::System::Guid);
            virtual(31) fn WriteInt32Text(value: i32);
            inst fn WriteInt64(value: i64);
            virtual(32) fn WriteInt64Text(value: i64);
            virtual(43) fn WriteListSeparator();
            inst fn WriteMultiByteInt32(i: i32);
            inst fn WriteName(s: __il::Gc<__il::Il2CppString>);
            inst fn WriteNode(nodeType: crate::System::Xml::XmlBinaryNodeType);
            inst fn WritePrefixNode(nodeType: crate::System::Xml::XmlBinaryNodeType, ch: i32);
            virtual(46) fn WriteQualifiedName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(18) fn WriteStartAttribute_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteStartAttribute";
            virtual(20) fn WriteStartAttribute_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartAttribute";
            virtual(9) fn WriteStartElement_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            virtual(11) fn WriteStartElement_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartElement";
            virtual(42) fn WriteStartListText();
            inst fn WriteTextNode(nodeType: crate::System::Xml::XmlBinaryNodeType);
            inst fn WriteTextNodeWithInt64(nodeType: crate::System::Xml::XmlBinaryNodeType, value: i64);
            inst fn WriteTextNodeWithLength(nodeType: crate::System::Xml::XmlBinaryNodeType, length: i32);
            virtual(29) fn WriteText_Il2CppArray_i32_i32_2(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteText";
            virtual(30) fn WriteText_Il2CppArray_i32_i32_3(chars: __il::Gc<__il::Il2CppArray<u8>>, charOffset: i32, charCount: i32) = "WriteText";
            virtual(27) fn WriteText_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteText";
            virtual(28) fn WriteText_XmlDictionaryString0(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteText";
            inst fn WriteTimeSpanArray(array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32);
            virtual(40) fn WriteTimeSpanText(value: crate::System::TimeSpan);
            virtual(34) fn WriteUInt64Text(value: u64);
            virtual(39) fn WriteUniqueIdText(value: __il::Gc<crate::System::Xml::UniqueId>);
            virtual(15) fn WriteXmlnsAttribute_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteXmlnsAttribute";
            virtual(17) fn WriteXmlnsAttribute_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteXmlnsAttribute";
            inst fn WroteAttributeValue();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryNodeWriter+AttributeValue")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryNodeWriter/AttributeValue", feature = "System+Xml+XmlBinaryNodeWriter+AttributeValue")]
    struct XmlBinaryNodeWriter_AttributeValue {
        fields {
            pub captureText: __il::Gc<__il::Il2CppString>,
            pub captureXText: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub captureStream: __il::Gc<crate::System::IO::MemoryStream>,
        }
        methods {
            inst fn Clear();
            inst fn WriteBase64Text(trailBytes: __il::Gc<__il::Il2CppArray<u8>>, trailByteCount: i32, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn WriteText_Il2CppString0(s: __il::Gc<__il::Il2CppString>) = "WriteText";
            inst fn WriteText_XmlDictionaryString1(s: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteText";
            inst fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlBinaryNodeWriter>);
        }
    }
}
