use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryReader", feature = "System+Xml+XmlBinaryReader")]
    class XmlBinaryReader: crate::System::Xml::XmlBaseReader {
        fields {
            pub isTextWithEndElement: bool,
            pub buffered: bool,
            pub arrayState: crate::System::Xml::XmlBinaryReader_ArrayState,
            pub arrayCount: i32,
            pub maxBytesPerRead: i32,
            pub arrayNodeType: crate::System::Xml::XmlBinaryNodeType,
            pub onClose: __il::Gc<crate::System::Xml::OnXmlDictionaryReaderClose>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBinaryReader+ArrayState")]
            pub ArrayState = crate::System::Xml::XmlBinaryReader_ArrayState;
        }
        methods {
            inst fn CanOptimizeReadElementContent() -> bool;
            inst fn CheckArray(array: __il::Gc<crate::System::Array>, offset: i32, count: i32);
            virtual(52) fn Close();
            inst fn GetNodeType() -> crate::System::Xml::XmlBinaryNodeType;
            inst fn InsertNode(nodeType: crate::System::Xml::XmlBinaryNodeType, length: i32);
            virtual(97) fn IsStartArray_ByRefMut0(_cordl_type: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool = "IsStartArray";
            inst fn IsStartArray_Il2CppString_Il2CppString_XmlBinaryNodeType1(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, nodeType: crate::System::Xml::XmlBinaryNodeType) -> bool = "IsStartArray";
            inst fn IsStartArray_XmlDictionaryString_XmlDictionaryString_XmlBinaryNodeType2(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, nodeType: crate::System::Xml::XmlBinaryNodeType) -> bool = "IsStartArray";
            inst fn IsValidArrayType(nodeType: crate::System::Xml::XmlBinaryNodeType) -> bool;
            inst fn MoveToArrayElement();
            inst fn MoveToAtomicTextWithEndElement() -> __il::Gc<crate::System::Xml::XmlBaseReader_XmlAtomicTextNode>;
            inst fn MoveToInitial(quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>, session: __il::Gc<crate::System::Xml::XmlBinaryReaderSession>, onClose: __il::Gc<crate::System::Xml::OnXmlDictionaryReaderClose>);
            ctor fn New();
            virtual(50) fn Read() -> bool;
            inst fn ReadArray_0() = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_1(array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_10(array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_13(array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_16(array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_19(array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_22(array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_25(array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_28(array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_4(array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadArray_Il2CppArray_i32_i32_7(array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(105) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_11(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(107) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_14(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(109) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_17(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(99) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_2(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(111) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_20(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(113) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_23(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(115) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_26(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(117) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_29(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(101) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_5(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(103) fn ReadArray_Il2CppString_Il2CppString_Il2CppArray_i32_i32_8(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(106) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_12(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(108) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_15(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(110) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_18(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(112) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_21(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(114) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_24(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(116) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_27(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(100) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_3(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(118) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_30(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(102) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_6(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(104) fn ReadArray_XmlDictionaryString_XmlDictionaryString_Il2CppArray_i32_i32_9(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            inst fn ReadAttributeText(textNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlAttributeTextNode>);
            inst fn ReadAttributes();
            inst fn ReadAttributes2();
            inst fn ReadBinaryText(textNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlTextNode>, length: i32);
            inst fn ReadDictionaryKey() -> i32;
            inst fn ReadDictionaryName(s: __il::Gc<crate::System::Xml::StringHandle>);
            virtual(31) fn ReadElementContentAsBoolean() -> bool;
            virtual(32) fn ReadElementContentAsDateTime() -> crate::System::DateTime;
            virtual(35) fn ReadElementContentAsDecimal() -> crate::System::Decimal;
            virtual(33) fn ReadElementContentAsDouble() -> f64;
            virtual(34) fn ReadElementContentAsFloat() -> f32;
            virtual(91) fn ReadElementContentAsGuid() -> crate::System::Guid;
            virtual(36) fn ReadElementContentAsInt() -> i32;
            virtual(38) fn ReadElementContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(92) fn ReadElementContentAsTimeSpan() -> crate::System::TimeSpan;
            inst fn ReadMultiByteUInt31() -> i32;
            inst fn ReadName_PrefixHandle2(prefix: __il::Gc<crate::System::Xml::PrefixHandle>) = "ReadName";
            inst fn ReadName_StringHandle1(handle: __il::Gc<crate::System::Xml::StringHandle>) = "ReadName";
            inst fn ReadName_ValueHandle0(value: __il::Gc<crate::System::Xml::ValueHandle>) = "ReadName";
            inst fn ReadNode() -> bool;
            inst fn ReadPartialBinaryText(withEndElement: bool, length: i32);
            inst fn ReadPartialUTF8Text(withEndElement: bool, length: i32);
            inst fn ReadPartialUnicodeText(withEndElement: bool, length: i32);
            inst fn ReadText(textNode: __il::Gc<crate::System::Xml::XmlBaseReader_XmlTextNode>, _cordl_type: crate::System::Xml::ValueHandleType, length: i32);
            inst fn ReadTextWithEndElement();
            inst fn ReadUInt16() -> i32;
            inst fn ReadUInt31() -> i32;
            inst fn ReadUInt8() -> i32;
            inst fn ReadUnicodeText(withEndElement: bool, length: i32);
            inst fn SetInput(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>, session: __il::Gc<crate::System::Xml::XmlBinaryReaderSession>, onClose: __il::Gc<crate::System::Xml::OnXmlDictionaryReaderClose>);
            inst fn SkipArrayElements(count: i32);
            inst fn SkipNodeType();
            virtual(98) fn TryGetArrayLength(count: __il::ByRefMut<i32>) -> bool;
            virtual(84) fn TryGetBase64ContentLength(length: __il::ByRefMut<i32>) -> bool;
            inst fn VerifyWhitespace();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryReader+ArrayState")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryReader/ArrayState")]
    enum XmlBinaryReader_ArrayState: i32 {
        Content = 2i32,
        Element = 1i32,
        None = 0i32,
    }
}
