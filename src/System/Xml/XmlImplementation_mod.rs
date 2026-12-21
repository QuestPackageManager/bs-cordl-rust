use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlImplementation")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlImplementation", feature = "System+Xml+XmlImplementation")]
    class XmlImplementation: __il::Il2CppObject {
        fields {
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
        }
        methods {
            virtual(4) fn CreateDocument() -> __il::Gc<crate::System::Xml::XmlDocument>;
            ctor fn New_0();
            ctor fn New_XmlNameTable1(nt: __il::Gc<crate::System::Xml::XmlNameTable>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlNameTable1(nt: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
        }
    }
}
