use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDictionaryWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDictionaryWriter", feature = "System+Xml+XmlDictionaryWriter")]
    class XmlDictionaryWriter: crate::System::Xml::XmlWriter, contract = XmlDictionaryWriter_Methods {
        types {
            #[cfg(feature = "System+Xml+XmlDictionaryWriter+XmlWrappedWriter")]
            pub XmlWrappedWriter = crate::System::Xml::XmlDictionaryWriter_XmlWrappedWriter;
        }
        methods {
            inst fn CheckArray(array: __il::Gc<crate::System::Array>, offset: i32, count: i32);
            static fn CreateBinaryWriter_IXmlDictionary1(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>) -> __il::Gc<crate::System::Xml::XmlDictionaryWriter> = "CreateBinaryWriter";
            static fn CreateBinaryWriter_IXmlDictionary_XmlBinaryWriterSession2(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, session: __il::Gc<crate::System::Xml::XmlBinaryWriterSession>) -> __il::Gc<crate::System::Xml::XmlDictionaryWriter> = "CreateBinaryWriter";
            static fn CreateBinaryWriter_IXmlDictionary_XmlBinaryWriterSession__cordl_bool3(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, session: __il::Gc<crate::System::Xml::XmlBinaryWriterSession>, ownsStream: bool) -> __il::Gc<crate::System::Xml::XmlDictionaryWriter> = "CreateBinaryWriter";
            static fn CreateBinaryWriter_Stream0(stream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::Xml::XmlDictionaryWriter> = "CreateBinaryWriter";
            static fn CreateDictionaryWriter(writer: __il::Gc<crate::System::Xml::XmlWriter>) -> __il::Gc<crate::System::Xml::XmlDictionaryWriter>;
            static fn CreateTextWriter(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, ownsStream: bool) -> __il::Gc<crate::System::Xml::XmlDictionaryWriter>;
            ctor fn New();
            inst fn WriteArrayNode_Il2CppString_Il2CppString_Il2CppString_Type0(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) = "WriteArrayNode";
            inst fn WriteArrayNode_Il2CppString_XmlDictionaryString_XmlDictionaryString_Type1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, _cordl_type: __il::Gc<crate::System::Type>) = "WriteArrayNode";
            inst fn WriteArrayNode_Type2(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, _cordl_type: __il::Gc<crate::System::Type>) = "WriteArrayNode";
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
            inst fn WriteElementNode(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, defattr: bool);
            virtual(58) fn WriteNode_XmlDictionaryReader1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, defattr: bool) = "WriteNode";
            virtual(44) fn WriteNode_XmlReader0(reader: __il::Gc<crate::System::Xml::XmlReader>, defattr: bool) = "WriteNode";
            virtual(51) fn WriteQualifiedName(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(47) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(46) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(50) fn WriteString(value: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(57) fn WriteTextNode(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, isAttribute: bool);
            virtual(55) fn WriteValue_Guid3(value: crate::System::Guid) = "WriteValue";
            virtual(53) fn WriteValue_IStreamProvider1(value: __il::Gc<crate::System::Xml::IStreamProvider>) = "WriteValue";
            virtual(56) fn WriteValue_TimeSpan4(value: crate::System::TimeSpan) = "WriteValue";
            virtual(54) fn WriteValue_UniqueId2(value: __il::Gc<crate::System::Xml::UniqueId>) = "WriteValue";
            virtual(52) fn WriteValue_XmlDictionaryString0(value: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteValue";
            virtual(48) fn WriteXmlnsAttribute_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) = "WriteXmlnsAttribute";
            virtual(49) fn WriteXmlnsAttribute_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteXmlnsAttribute";
            inst fn _ctor() = ".ctor";
        }
    }
}
