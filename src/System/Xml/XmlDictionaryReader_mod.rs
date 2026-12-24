use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDictionaryReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDictionaryReader", feature = "System+Xml+XmlDictionaryReader")]
    class XmlDictionaryReader: crate::System::Xml::XmlReader, contract = XmlDictionaryReader_Methods {
        types {
            #[cfg(feature = "System+Xml+XmlDictionaryReader+XmlWrappedReader")]
            pub XmlWrappedReader = crate::System::Xml::XmlDictionaryReader_XmlWrappedReader;
        }
        methods {
            inst fn CheckArray(array: __il::Gc<crate::System::Array>, offset: i32, count: i32);
            static fn CreateBinaryReader_IXmlDictionary_XmlDictionaryReaderQuotas1(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>) -> __il::Gc<crate::System::Xml::XmlDictionaryReader> = "CreateBinaryReader";
            static fn CreateBinaryReader_IXmlDictionary_XmlDictionaryReaderQuotas_XmlBinaryReaderSession2(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>, session: __il::Gc<crate::System::Xml::XmlBinaryReaderSession>) -> __il::Gc<crate::System::Xml::XmlDictionaryReader> = "CreateBinaryReader";
            static fn CreateBinaryReader_IXmlDictionary_XmlDictionaryReaderQuotas_XmlBinaryReaderSession_OnXmlDictionaryReaderClose3(stream: __il::Gc<crate::System::IO::Stream>, dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>, session: __il::Gc<crate::System::Xml::XmlBinaryReaderSession>, onClose: __il::Gc<crate::System::Xml::OnXmlDictionaryReaderClose>) -> __il::Gc<crate::System::Xml::XmlDictionaryReader> = "CreateBinaryReader";
            static fn CreateBinaryReader_XmlDictionaryReaderQuotas0(stream: __il::Gc<crate::System::IO::Stream>, quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>) -> __il::Gc<crate::System::Xml::XmlDictionaryReader> = "CreateBinaryReader";
            static fn CreateDictionaryReader(reader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Xml::XmlDictionaryReader>;
            static fn CreateTextReader_Encoding_XmlDictionaryReaderQuotas_OnXmlDictionaryReaderClose1(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>, onClose: __il::Gc<crate::System::Xml::OnXmlDictionaryReaderClose>) -> __il::Gc<crate::System::Xml::XmlDictionaryReader> = "CreateTextReader";
            static fn CreateTextReader_XmlDictionaryReaderQuotas0(stream: __il::Gc<crate::System::IO::Stream>, quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>) -> __il::Gc<crate::System::Xml::XmlDictionaryReader> = "CreateTextReader";
            virtual(83) fn IndexOfLocalName(localNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> i32;
            virtual(78) fn IsLocalName_Il2CppString0(localName: __il::Gc<__il::Il2CppString>) -> bool = "IsLocalName";
            virtual(79) fn IsLocalName_XmlDictionaryString1(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsLocalName";
            virtual(80) fn IsNamespaceUri_Il2CppString0(namespaceUri: __il::Gc<__il::Il2CppString>) -> bool = "IsNamespaceUri";
            virtual(81) fn IsNamespaceUri_XmlDictionaryString1(namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsNamespaceUri";
            virtual(97) fn IsStartArray(_cordl_type: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool;
            virtual(82) fn IsStartElement(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool;
            inst fn IsTextNode(nodeType: crate::System::Xml::XmlNodeType) -> bool;
            virtual(77) fn MoveToStartElement();
            ctor fn New();
            virtual(99) fn ReadArray_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(109) fn ReadArray_Il2CppString_Il2CppString10(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(111) fn ReadArray_Il2CppString_Il2CppString12(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(113) fn ReadArray_Il2CppString_Il2CppString14(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(115) fn ReadArray_Il2CppString_Il2CppString16(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(117) fn ReadArray_Il2CppString_Il2CppString18(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(101) fn ReadArray_Il2CppString_Il2CppString2(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(103) fn ReadArray_Il2CppString_Il2CppString4(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(105) fn ReadArray_Il2CppString_Il2CppString6(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(107) fn ReadArray_Il2CppString_Il2CppString8(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(100) fn ReadArray_XmlDictionaryString_XmlDictionaryString1(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<bool>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(110) fn ReadArray_XmlDictionaryString_XmlDictionaryString11(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<f64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(112) fn ReadArray_XmlDictionaryString_XmlDictionaryString13(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(114) fn ReadArray_XmlDictionaryString_XmlDictionaryString15(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(116) fn ReadArray_XmlDictionaryString_XmlDictionaryString17(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::Guid>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(118) fn ReadArray_XmlDictionaryString_XmlDictionaryString19(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<crate::System::TimeSpan>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(102) fn ReadArray_XmlDictionaryString_XmlDictionaryString3(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i16>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(104) fn ReadArray_XmlDictionaryString_XmlDictionaryString5(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(106) fn ReadArray_XmlDictionaryString_XmlDictionaryString7(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<i64>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(108) fn ReadArray_XmlDictionaryString_XmlDictionaryString9(localName: __il::Gc<crate::System::Xml::XmlDictionaryString>, namespaceUri: __il::Gc<crate::System::Xml::XmlDictionaryString>, array: __il::Gc<__il::Il2CppArray<f32>>, offset: i32, count: i32) -> i32 = "ReadArray";
            virtual(30) fn ReadContentAs(_cordl_type: __il::Gc<crate::System::Type>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(86) fn ReadContentAsBase64_0() -> __il::Gc<__il::Il2CppArray<u8>> = "ReadContentAsBase64";
            inst fn ReadContentAsBase64_i32_i32_1(maxByteArrayContentLength: i32, maxInitialCount: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "ReadContentAsBase64";
            inst fn ReadContentAsBytes(base64: bool, maxByteArrayContentLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(87) fn ReadContentAsChars(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) -> i32;
            virtual(26) fn ReadContentAsDecimal() -> crate::System::Decimal;
            virtual(25) fn ReadContentAsFloat() -> f32;
            virtual(89) fn ReadContentAsGuid() -> crate::System::Guid;
            virtual(29) fn ReadContentAsString_0() -> __il::Gc<__il::Il2CppString> = "ReadContentAsString";
            inst fn ReadContentAsString_i32_1(maxStringContentLength: i32) -> __il::Gc<__il::Il2CppString> = "ReadContentAsString";
            virtual(90) fn ReadContentAsTimeSpan() -> crate::System::TimeSpan;
            virtual(88) fn ReadContentAsUniqueId() -> __il::Gc<crate::System::Xml::UniqueId>;
            virtual(93) fn ReadElementContentAsBase64() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(31) fn ReadElementContentAsBoolean() -> bool;
            virtual(32) fn ReadElementContentAsDateTime() -> crate::System::DateTime;
            virtual(35) fn ReadElementContentAsDecimal() -> crate::System::Decimal;
            virtual(33) fn ReadElementContentAsDouble() -> f64;
            virtual(34) fn ReadElementContentAsFloat() -> f32;
            virtual(91) fn ReadElementContentAsGuid() -> crate::System::Guid;
            virtual(36) fn ReadElementContentAsInt() -> i32;
            virtual(37) fn ReadElementContentAsLong() -> i64;
            virtual(38) fn ReadElementContentAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(92) fn ReadElementContentAsTimeSpan() -> crate::System::TimeSpan;
            virtual(64) fn ReadString_0() -> __il::Gc<__il::Il2CppString> = "ReadString";
            inst fn ReadString_i32_1(maxStringContentLength: i32) -> __il::Gc<__il::Il2CppString> = "ReadString";
            virtual(85) fn ReadValueAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(98) fn TryGetArrayLength(count: __il::ByRefMut<i32>) -> bool;
            virtual(84) fn TryGetBase64ContentLength(length: __il::ByRefMut<i32>) -> bool;
            virtual(94) fn TryGetLocalNameAsDictionaryString(localName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            virtual(95) fn TryGetNamespaceUriAsDictionaryString(namespaceUri: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            virtual(96) fn TryGetValueAsDictionaryString(value: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(76) fn get_Quotas() -> __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>;
        }
    }
}
