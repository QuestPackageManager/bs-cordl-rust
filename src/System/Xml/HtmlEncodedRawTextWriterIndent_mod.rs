use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+HtmlEncodedRawTextWriterIndent")]
cordl_type! {
    #[il2cpp("System.Xml", "HtmlEncodedRawTextWriterIndent", feature = "System+Xml+HtmlEncodedRawTextWriterIndent")]
    class HtmlEncodedRawTextWriterIndent: crate::System::Xml::HtmlEncodedRawTextWriter, fields_at = 0xec {
        fields {
            pub indentLevel: i32,
            pub endBlockPos: i32,
            pub indentChars: __il::Gc<__il::Il2CppString>,
            pub newLineOnAttributes: bool,
        }
        methods {
            virtual(60) fn FlushBuffer();
            inst fn Init(settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_Stream1(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New_TextWriter0(writer: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            virtual(49) fn StartElementContent();
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(51) fn WriteEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn WriteIndent();
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Stream1(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
            inst fn _ctor_TextWriter0(writer: __il::Gc<crate::System::IO::TextWriter>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
        }
    }
}
