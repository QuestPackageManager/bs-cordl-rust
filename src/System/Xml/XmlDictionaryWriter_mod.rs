use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDictionaryWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDictionaryWriter", feature = "System+Xml+XmlDictionaryWriter")]
    class XmlDictionaryWriter: crate::System::Xml::XmlWriter {
        types {
            #[cfg(feature = "System+Xml+XmlDictionaryWriter+XmlWrappedWriter")]
            pub XmlWrappedWriter = crate::System::Xml::XmlDictionaryWriter_XmlWrappedWriter;
        }
        methods {
            inst fn CheckArray(array: __il::Gc<crate::System::Array>, offset: i32, count: i32);
            static fn CreateDictionaryWriter(writer: __il::Gc<crate::System::Xml::XmlWriter>) -> __il::Gc<crate::System::Xml::XmlDictionaryWriter>;
            static fn CreateTextWriter(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, ownsStream: bool) -> __il::Gc<crate::System::Xml::XmlDictionaryWriter>;
            ctor fn New();
            inst fn WriteArrayNode_Il2CppString_Il2CppString_Il2CppString_Type0(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) = "WriteArrayNode";
            inst fn WriteArrayNode_Il2CppString_XmlDictionaryString_XmlDictionaryString_Type1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, _cordl_type: __il::Gc<crate::System::Type>) = "WriteArrayNode";
            inst fn WriteArrayNode_Type2(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, _cordl_type: __il::Gc<crate::System::Type>) = "WriteArrayNode";
            virtual(55) fn WriteArray_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) = "WriteArray";
            virtual(65) fn WriteArray_Il2CppString_Il2CppString10(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) = "WriteArray";
            virtual(67) fn WriteArray_Il2CppString_Il2CppString12(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) = "WriteArray";
            virtual(69) fn WriteArray_Il2CppString_Il2CppString14(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) = "WriteArray";
            virtual(71) fn WriteArray_Il2CppString_Il2CppString16(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) = "WriteArray";
            virtual(73) fn WriteArray_Il2CppString_Il2CppString18(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) = "WriteArray";
            virtual(57) fn WriteArray_Il2CppString_Il2CppString2(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) = "WriteArray";
            virtual(59) fn WriteArray_Il2CppString_Il2CppString4(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) = "WriteArray";
            virtual(61) fn WriteArray_Il2CppString_Il2CppString6(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) = "WriteArray";
            virtual(63) fn WriteArray_Il2CppString_Il2CppString8(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) = "WriteArray";
            virtual(56) fn WriteArray_XmlDictionaryString_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) = "WriteArray";
            virtual(66) fn WriteArray_XmlDictionaryString_XmlDictionaryString11(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) = "WriteArray";
            virtual(68) fn WriteArray_XmlDictionaryString_XmlDictionaryString13(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) = "WriteArray";
            virtual(70) fn WriteArray_XmlDictionaryString_XmlDictionaryString15(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) = "WriteArray";
            virtual(72) fn WriteArray_XmlDictionaryString_XmlDictionaryString17(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) = "WriteArray";
            virtual(74) fn WriteArray_XmlDictionaryString_XmlDictionaryString19(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) = "WriteArray";
            virtual(58) fn WriteArray_XmlDictionaryString_XmlDictionaryString3(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) = "WriteArray";
            virtual(60) fn WriteArray_XmlDictionaryString_XmlDictionaryString5(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) = "WriteArray";
            virtual(62) fn WriteArray_XmlDictionaryString_XmlDictionaryString7(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) = "WriteArray";
            virtual(64) fn WriteArray_XmlDictionaryString_XmlDictionaryString9(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) = "WriteArray";
            inst fn WriteElementNode(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, defattr: bool);
            virtual(54) fn WriteNode_XmlDictionaryReader1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, defattr: bool) = "WriteNode";
            virtual(43) fn WriteNode_XmlReader0(reader: __il::Gc<crate::System::Xml::XmlReader>, defattr: bool) = "WriteNode";
            virtual(50) fn WriteQualifiedName(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(46) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(45) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(49) fn WriteString(value: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(53) fn WriteTextNode(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, isAttribute: bool);
            virtual(51) fn WriteValue_Guid0(value: crate::System::Guid) = "WriteValue";
            virtual(52) fn WriteValue_TimeSpan1(value: crate::System::TimeSpan) = "WriteValue";
            virtual(47) fn WriteXmlnsAttribute_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) = "WriteXmlnsAttribute";
            virtual(48) fn WriteXmlnsAttribute_XmlDictionaryString1(prefix: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteXmlnsAttribute";
            inst fn _ctor() = ".ctor";
        }
    }
}
