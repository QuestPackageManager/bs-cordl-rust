use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWriter", feature = "System+Xml+XmlWriter")]
    class XmlWriter: __il::Il2CppObject, contract = XmlWriter_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub writeNodeBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        }
        methods {
            virtual(28) fn Close();
            static fn Create_Stream0(output: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) -> __il::Gc<crate::System::Xml::XmlWriter> = "Create";
            static fn Create_TextWriter1(output: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) -> __il::Gc<crate::System::Xml::XmlWriter> = "Create";
            inst fn Dispose_0() = "Dispose";
            virtual(45) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            abstract(29) fn Flush();
            abstract(30) fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn WriteAttributeString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttributeString";
            inst fn WriteAttributeString_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttributeString";
            inst fn WriteAttributeString_Il2CppString_Il2CppString2(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttributeString";
            virtual(43) fn WriteAttributes(reader: __il::Gc<crate::System::Xml::XmlReader>, defattr: bool);
            abstract(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(26) fn WriteBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            abstract(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            abstract(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            abstract(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            abstract(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            abstract(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            inst fn WriteElementString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteElementString";
            inst fn WriteElementString_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteElementString";
            abstract(13) fn WriteEndAttribute();
            abstract(7) fn WriteEndDocument();
            abstract(10) fn WriteEndElement();
            abstract(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            abstract(11) fn WriteFullEndElement();
            virtual(44) fn WriteNode(reader: __il::Gc<crate::System::Xml::XmlReader>, defattr: bool);
            abstract(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(33) fn WriteQualifiedName(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            abstract(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            abstract(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            abstract(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            abstract(5) fn WriteStartDocument_0() = "WriteStartDocument";
            abstract(6) fn WriteStartDocument__cordl_bool1(standalone: bool) = "WriteStartDocument";
            inst fn WriteStartElement_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            inst fn WriteStartElement_Il2CppString2(localName: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            abstract(9) fn WriteStartElement_Il2CppString_Il2CppString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            abstract(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            abstract(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            virtual(37) fn WriteValue_DateTime3(value: crate::System::DateTime) = "WriteValue";
            virtual(40) fn WriteValue_Decimal6(value: crate::System::Decimal) = "WriteValue";
            virtual(34) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(35) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(36) fn WriteValue__cordl_bool2(value: bool) = "WriteValue";
            virtual(39) fn WriteValue_f32_5(value: f32) = "WriteValue";
            virtual(38) fn WriteValue_f64_4(value: f64) = "WriteValue";
            virtual(41) fn WriteValue_i32_7(value: i32) = "WriteValue";
            virtual(42) fn WriteValue_i64_8(value: i64) = "WriteValue";
            abstract(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            abstract(27) fn get_WriteState() -> crate::System::Xml::WriteState;
            virtual(32) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(31) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
