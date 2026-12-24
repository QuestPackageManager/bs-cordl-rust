use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryWriter", feature = "System+Xml+XmlBinaryWriter")]
    class XmlBinaryWriter: crate::System::Xml::XmlBaseWriter {
        fields {
            pub writer: __il::Gc<crate::System::Xml::XmlBinaryNodeWriter>,
            pub chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub bytes: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn CheckArray(array: __il::Gc<crate::System::Array>, offset: i32, count: i32);
            ctor fn New();
            inst fn SetOutput(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, session: __il::Gc<crate::System::Xml::XmlBinaryWriterSession>, ownsStream: bool);
            inst fn UnsafeWriteArray_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, nodeType: crate::System::Xml::XmlBinaryNodeType, count: i32, array: __il::Gc<__il::Il2CppObject>, arrayMax: __il::Gc<__il::Il2CppObject>) = "UnsafeWriteArray";
            inst fn UnsafeWriteArray_XmlDictionaryString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, nodeType: crate::System::Xml::XmlBinaryNodeType, count: i32, array: __il::Gc<__il::Il2CppObject>, arrayMax: __il::Gc<__il::Il2CppObject>) = "UnsafeWriteArray";
            virtual(59) fn WriteArray_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) = "WriteArray";
            virtual(69) fn WriteArray_Il2CppString_Il2CppString10(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) = "WriteArray";
            virtual(71) fn WriteArray_Il2CppString_Il2CppString12(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) = "WriteArray";
            virtual(73) fn WriteArray_Il2CppString_Il2CppString14(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) = "WriteArray";
            virtual(75) fn WriteArray_Il2CppString_Il2CppString16(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) = "WriteArray";
            virtual(77) fn WriteArray_Il2CppString_Il2CppString18(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) = "WriteArray";
            virtual(61) fn WriteArray_Il2CppString_Il2CppString2(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) = "WriteArray";
            virtual(63) fn WriteArray_Il2CppString_Il2CppString4(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) = "WriteArray";
            virtual(65) fn WriteArray_Il2CppString_Il2CppString6(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) = "WriteArray";
            virtual(67) fn WriteArray_Il2CppString_Il2CppString8(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) = "WriteArray";
            virtual(60) fn WriteArray_XmlDictionaryString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) = "WriteArray";
            virtual(70) fn WriteArray_XmlDictionaryString_XmlDictionaryString11(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) = "WriteArray";
            virtual(72) fn WriteArray_XmlDictionaryString_XmlDictionaryString13(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) = "WriteArray";
            virtual(74) fn WriteArray_XmlDictionaryString_XmlDictionaryString15(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) = "WriteArray";
            virtual(76) fn WriteArray_XmlDictionaryString_XmlDictionaryString17(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) = "WriteArray";
            virtual(78) fn WriteArray_XmlDictionaryString_XmlDictionaryString19(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) = "WriteArray";
            virtual(62) fn WriteArray_XmlDictionaryString_XmlDictionaryString3(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) = "WriteArray";
            virtual(64) fn WriteArray_XmlDictionaryString_XmlDictionaryString5(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) = "WriteArray";
            virtual(66) fn WriteArray_XmlDictionaryString_XmlDictionaryString7(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) = "WriteArray";
            virtual(68) fn WriteArray_XmlDictionaryString_XmlDictionaryString9(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) = "WriteArray";
            inst fn WriteEndArray();
            inst fn WriteStartArray_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, count: i32) = "WriteStartArray";
            inst fn WriteStartArray_XmlDictionaryString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, count: i32) = "WriteStartArray";
            virtual(57) fn WriteTextNode(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, attribute: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
