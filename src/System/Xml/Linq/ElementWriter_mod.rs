use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+ElementWriter")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "ElementWriter", feature = "System+Xml+Linq+ElementWriter")]
    struct ElementWriter {
        fields {
            pub _writer: __il::Gc<crate::System::Xml::XmlWriter>,
            pub _resolver: crate::System::Xml::Linq::NamespaceResolver,
        }
        methods {
            inst fn GetPrefixOfNamespace(ns: __il::Gc<crate::System::Xml::Linq::XNamespace>, allowDefaultNamespace: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn PushAncestors(e: __il::Gc<crate::System::Xml::Linq::XElement>);
            inst fn PushElement(e: __il::Gc<crate::System::Xml::Linq::XElement>);
            inst fn WriteElement(e: __il::Gc<crate::System::Xml::Linq::XElement>);
            inst fn WriteEndElement();
            inst fn WriteFullEndElement();
            inst fn WriteStartElement(e: __il::Gc<crate::System::Xml::Linq::XElement>);
            inst fn _ctor(writer: __il::Gc<crate::System::Xml::XmlWriter>) = ".ctor";
        }
    }
}
