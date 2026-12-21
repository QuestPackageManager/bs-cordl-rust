use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlWriter", feature = "System+Xml+XmlWriter")]
    class XmlWriter: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub writeNodeBuffer: __il::Gc<__il::Il2CppArray<char>>,
        }
        methods {
            virtual(28) fn Close();
            static fn Create_Stream0(output: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) -> __il::Gc<crate::System::Xml::XmlWriter> = "Create";
            static fn Create_TextWriter1(output: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) -> __il::Gc<crate::System::Xml::XmlWriter> = "Create";
            inst fn Dispose_0() = "Dispose";
            virtual(45) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(29) fn Flush();
            virtual(30) fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn WriteAttributeString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttributeString";
            inst fn WriteAttributeString_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttributeString";
            inst fn WriteAttributeString_Il2CppString_Il2CppString2(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteAttributeString";
            virtual(43) fn WriteAttributes(reader: __il::Gc<crate::System::Xml::XmlReader>, defattr: bool);
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(26) fn WriteBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: char);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<char>>, index: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            inst fn WriteElementString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteElementString";
            inst fn WriteElementString_Il2CppString_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "WriteElementString";
            virtual(13) fn WriteEndAttribute();
            virtual(7) fn WriteEndDocument();
            virtual(10) fn WriteEndElement();
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(11) fn WriteFullEndElement();
            virtual(44) fn WriteNode(reader: __il::Gc<crate::System::Xml::XmlReader>, defattr: bool);
            virtual(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(33) fn WriteQualifiedName(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<char>>, index: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(5) fn WriteStartDocument_0() = "WriteStartDocument";
            virtual(6) fn WriteStartDocument__cordl_bool1(standalone: bool) = "WriteStartDocument";
            inst fn WriteStartElement_Il2CppString0(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            inst fn WriteStartElement_Il2CppString2(localName: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            virtual(9) fn WriteStartElement_Il2CppString_Il2CppString1(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteStartElement";
            virtual(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: char, highChar: char);
            virtual(37) fn WriteValue_DateTime3(value: crate::System::DateTime) = "WriteValue";
            virtual(40) fn WriteValue_Decimal6(value: crate::System::Decimal) = "WriteValue";
            virtual(34) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(35) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(36) fn WriteValue__cordl_bool2(value: bool) = "WriteValue";
            virtual(39) fn WriteValue_f32_5(value: f32) = "WriteValue";
            virtual(38) fn WriteValue_f64_4(value: f64) = "WriteValue";
            virtual(41) fn WriteValue_i32_7(value: i32) = "WriteValue";
            virtual(42) fn WriteValue_i64_8(value: i64) = "WriteValue";
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            virtual(27) fn get_WriteState() -> crate::System::Xml::WriteState;
            virtual(32) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(31) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
