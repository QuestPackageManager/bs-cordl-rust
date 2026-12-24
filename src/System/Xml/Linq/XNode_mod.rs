use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XNode")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XNode", feature = "System+Xml+Linq+XNode")]
    class XNode: crate::System::Xml::Linq::XObject, contract = XNode_Methods {
        fields {
            pub next: __il::Gc<crate::System::Xml::Linq::XNode>,
        }
        methods {
            virtual(9) fn AppendText(sb: __il::Gc<crate::System::Text::StringBuilder>);
            abstract(10) fn CloneNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
            inst fn GetXmlString(o: crate::System::Xml::Linq::SaveOptions) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn Remove();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            abstract(8) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
