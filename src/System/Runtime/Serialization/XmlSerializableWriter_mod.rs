use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlSerializableWriter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlSerializableWriter", feature = "System+Runtime+Serialization+XmlSerializableWriter")]
    class XmlSerializableWriter: crate::System::Xml::XmlWriter {
        fields {
            pub xmlWriter: __il::Gc<crate::System::Xml::XmlWriter>,
            pub depth: i32,
            pub obj: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn BeginWrite(xmlWriter: __il::Gc<crate::System::Xml::XmlWriter>, obj: __il::Gc<__il::Il2CppObject>);
            virtual(28) fn Close();
            inst fn EndWrite();
            virtual(29) fn Flush();
            virtual(30) fn LookupPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(25) fn WriteBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(26) fn WriteBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            virtual(14) fn WriteCData(text: __il::Gc<__il::Il2CppString>);
            virtual(18) fn WriteCharEntity(ch: __il::Il2CppChar);
            virtual(22) fn WriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            virtual(15) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(13) fn WriteEndAttribute();
            virtual(7) fn WriteEndDocument();
            virtual(10) fn WriteEndElement();
            virtual(17) fn WriteEntityRef(name: __il::Gc<__il::Il2CppString>);
            virtual(11) fn WriteFullEndElement();
            virtual(16) fn WriteProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            virtual(33) fn WriteQualifiedName(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(23) fn WriteRaw_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteRaw";
            virtual(24) fn WriteRaw_Il2CppString1(data: __il::Gc<__il::Il2CppString>) = "WriteRaw";
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(5) fn WriteStartDocument_0() = "WriteStartDocument";
            virtual(6) fn WriteStartDocument__cordl_bool1(standalone: bool) = "WriteStartDocument";
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteString(text: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteSurrogateCharEntity(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar);
            virtual(19) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            virtual(27) fn get_WriteState() -> crate::System::Xml::WriteState;
            virtual(32) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(31) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
