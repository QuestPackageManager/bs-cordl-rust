use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlExceptionHelper")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlExceptionHelper", feature = "System+Xml+XmlExceptionHelper")]
    class XmlExceptionHelper: __il::Il2CppObject {
        methods {
            static fn CreateConversionException(value: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Xml::XmlException>;
            static fn CreateEncodingException_Il2CppArray_i32_i32_Exception0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, exception: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Xml::XmlException> = "CreateEncodingException";
            static fn CreateEncodingException_Il2CppString_Exception1(value: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Xml::XmlException> = "CreateEncodingException";
            static fn GetName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetWhatWasFound(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>) -> __il::Gc<__il::Il2CppString>;
            static fn ThrowBase64DataExpected(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowConversionOverflow(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, value: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<__il::Il2CppString>);
            static fn ThrowDeclarationNotFirst(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowDuplicateAttribute(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, prefix1: __il::Gc<__il::Il2CppString>, prefix2: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            static fn ThrowDuplicateXmlnsAttribute(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            static fn ThrowEmptyNamespace(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowEndElementExpected(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            static fn ThrowInvalidBinaryFormat(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowInvalidCharRef(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowInvalidRootData(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowInvalidXml(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, b: u8);
            static fn ThrowMaxArrayLengthExceeded(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, maxArrayLength: i32);
            static fn ThrowMaxArrayLengthOrMaxItemsQuotaExceeded(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, maxQuota: i32);
            static fn ThrowMaxBytesPerReadExceeded(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, maxBytesPerRead: i32);
            static fn ThrowMaxDepthExceeded(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, maxDepth: i32);
            static fn ThrowMaxNameTableCharCountExceeded(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, maxNameTableCharCount: i32);
            static fn ThrowMaxStringContentLengthExceeded(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, maxStringContentLength: i32);
            static fn ThrowMultipleRootElements(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowProcessingInstructionNotSupported(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowStartElementExpected(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowTagMismatch(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, expectedPrefix: __il::Gc<__il::Il2CppString>, expectedLocalName: __il::Gc<__il::Il2CppString>, foundPrefix: __il::Gc<__il::Il2CppString>, foundLocalName: __il::Gc<__il::Il2CppString>);
            static fn ThrowTokenExpected_Il2CppChar0(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, expected: __il::Gc<__il::Il2CppString>, found: __il::Il2CppChar) = "ThrowTokenExpected";
            static fn ThrowTokenExpected_Il2CppString1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, expected: __il::Gc<__il::Il2CppString>, found: __il::Gc<__il::Il2CppString>) = "ThrowTokenExpected";
            static fn ThrowUndefinedPrefix(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, prefix: __il::Gc<__il::Il2CppString>);
            static fn ThrowUnexpectedEndElement(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowUnexpectedEndOfFile(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowXmlDictionaryStringIDOutOfRange(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            static fn ThrowXmlDictionaryStringIDUndefinedSession(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, key: i32);
            static fn ThrowXmlDictionaryStringIDUndefinedStatic(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, key: i32);
            static fn ThrowXmlException_Il2CppString0(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, res: __il::Gc<__il::Il2CppString>) = "ThrowXmlException";
            static fn ThrowXmlException_Il2CppString_Il2CppString1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, res: __il::Gc<__il::Il2CppString>, arg1: __il::Gc<__il::Il2CppString>) = "ThrowXmlException";
            static fn ThrowXmlException_Il2CppString_Il2CppString_Il2CppString2(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, res: __il::Gc<__il::Il2CppString>, arg1: __il::Gc<__il::Il2CppString>, arg2: __il::Gc<__il::Il2CppString>) = "ThrowXmlException";
            static fn ThrowXmlException_Il2CppString_Il2CppString_Il2CppString_Il2CppString3(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, res: __il::Gc<__il::Il2CppString>, arg1: __il::Gc<__il::Il2CppString>, arg2: __il::Gc<__il::Il2CppString>, arg3: __il::Gc<__il::Il2CppString>) = "ThrowXmlException";
            static fn ThrowXmlException_XmlException4(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, exception: __il::Gc<crate::System::Xml::XmlException>) = "ThrowXmlException";
        }
    }
}
