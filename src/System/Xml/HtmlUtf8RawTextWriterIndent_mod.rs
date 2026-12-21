use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+HtmlUtf8RawTextWriterIndent")]
cordl_type! {
    #[il2cpp("System.Xml", "HtmlUtf8RawTextWriterIndent", feature = "System+Xml+HtmlUtf8RawTextWriterIndent")]
    class HtmlUtf8RawTextWriterIndent: crate::System::Xml::HtmlUtf8RawTextWriter, fields_at = 0xbc {
        fields {
            pub indentLevel: i32,
            pub endBlockPos: i32,
            pub indentChars: __il::Gc<__il::Il2CppString>,
            pub newLineOnAttributes: bool,
        }
        methods {
            virtual(60) fn FlushBuffer();
            inst fn Init(settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>);
            virtual(49) fn StartElementContent();
            virtual(8) fn WriteDocType(name: __il::Gc<__il::Il2CppString>, pubid: __il::Gc<__il::Il2CppString>, sysid: __il::Gc<__il::Il2CppString>, subset: __il::Gc<__il::Il2CppString>);
            virtual(51) fn WriteEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn WriteIndent();
            virtual(12) fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            virtual(9) fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, settings: __il::Gc<crate::System::Xml::XmlWriterSettings>) = ".ctor";
        }
    }
}
