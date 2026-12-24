use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNodeWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNodeWriter", feature = "System+Xml+XmlNodeWriter")]
    class XmlNodeWriter: __il::Il2CppObject, contract = XmlNodeWriter_Methods {
        methods {
            abstract(5) fn Close();
            abstract(4) fn Flush();
            ctor fn New();
            abstract(45) fn WriteBase64Text(trailBuffer: __il::Gc<__il::Il2CppArray<u8>>, trailCount: i32, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            abstract(33) fn WriteBoolText(value: bool);
            abstract(8) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            abstract(22) fn WriteCharEntity(ch: i32);
            abstract(7) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            abstract(38) fn WriteDateTimeText(value: crate::System::DateTime);
            abstract(37) fn WriteDecimalText(value: crate::System::Decimal);
            abstract(6) fn WriteDeclaration();
            abstract(36) fn WriteDoubleText(value: f64);
            abstract(21) fn WriteEndAttribute();
            virtual(14) fn WriteEndElement_Il2CppArray_i32_i32_Il2CppArray_i32_i32_1(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32, localNameBuffer: __il::Gc<__il::Il2CppArray<u8>>, localNameOffset: i32, localNameLength: i32) = "WriteEndElement";
            abstract(13) fn WriteEndElement_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteEndElement";
            abstract(44) fn WriteEndListText();
            abstract(12) fn WriteEndStartElement(isEmpty: bool);
            abstract(25) fn WriteEscapedText_Il2CppArray_i32_i32_2(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteEscapedText";
            abstract(26) fn WriteEscapedText_Il2CppArray_i32_i32_3(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "WriteEscapedText";
            abstract(23) fn WriteEscapedText_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteEscapedText";
            abstract(24) fn WriteEscapedText_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteEscapedText";
            abstract(35) fn WriteFloatText(value: f32);
            abstract(41) fn WriteGuidText(value: crate::System::Guid);
            abstract(31) fn WriteInt32Text(value: i32);
            abstract(32) fn WriteInt64Text(value: i64);
            abstract(43) fn WriteListSeparator();
            abstract(46) fn WriteQualifiedName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(19) fn WriteStartAttribute_Il2CppArray_i32_i32_Il2CppArray_i32_i32_1(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32, localNameBuffer: __il::Gc<__il::Il2CppArray<u8>>, localNameOffset: i32, localNameLength: i32) = "WriteStartAttribute";
            abstract(18) fn WriteStartAttribute_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteStartAttribute";
            abstract(20) fn WriteStartAttribute_Il2CppString_XmlDictionaryString2(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartAttribute";
            virtual(10) fn WriteStartElement_Il2CppArray_i32_i32_Il2CppArray_i32_i32_1(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32, localNameBuffer: __il::Gc<__il::Il2CppArray<u8>>, localNameOffset: i32, localNameLength: i32) = "WriteStartElement";
            abstract(9) fn WriteStartElement_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            abstract(11) fn WriteStartElement_Il2CppString_XmlDictionaryString2(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteStartElement";
            abstract(42) fn WriteStartListText();
            abstract(29) fn WriteText_Il2CppArray_i32_i32_2(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteText";
            abstract(30) fn WriteText_Il2CppArray_i32_i32_3(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "WriteText";
            abstract(27) fn WriteText_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteText";
            abstract(28) fn WriteText_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteText";
            abstract(40) fn WriteTimeSpanText(value: crate::System::TimeSpan);
            abstract(34) fn WriteUInt64Text(value: u64);
            abstract(39) fn WriteUniqueIdText(value: __il::Gc<crate::System::Xml::UniqueId>);
            virtual(16) fn WriteXmlnsAttribute_Il2CppArray_i32_i32_Il2CppArray_i32_i32_1(prefixBuffer: __il::Gc<__il::Il2CppArray<u8>>, prefixOffset: i32, prefixLength: i32, nsBuffer: __il::Gc<__il::Il2CppArray<u8>>, nsOffset: i32, nsLength: i32) = "WriteXmlnsAttribute";
            abstract(15) fn WriteXmlnsAttribute_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteXmlnsAttribute";
            abstract(17) fn WriteXmlnsAttribute_Il2CppString_XmlDictionaryString2(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteXmlnsAttribute";
            inst fn _ctor() = ".ctor";
        }
    }
}
