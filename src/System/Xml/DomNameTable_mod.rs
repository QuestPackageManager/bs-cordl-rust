use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+DomNameTable")]
cordl_type! {
    #[il2cpp("System.Xml", "DomNameTable", feature = "System+Xml+DomNameTable")]
    class DomNameTable: __il::Il2CppObject {
        fields {
            pub entries: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlName>>>,
            pub count: i32,
            pub mask: i32,
            pub ownerDocument: __il::Gc<crate::System::Xml::XmlDocument>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
        }
        methods {
            inst fn AddName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) -> __il::Gc<crate::System::Xml::XmlName>;
            inst fn GetName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) -> __il::Gc<crate::System::Xml::XmlName>;
            inst fn Grow();
            ctor fn New(document: __il::Gc<crate::System::Xml::XmlDocument>);
            inst fn _ctor(document: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
        }
    }
}
