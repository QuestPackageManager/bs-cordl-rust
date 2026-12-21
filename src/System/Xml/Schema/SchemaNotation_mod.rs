use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaNotation")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaNotation", feature = "System+Xml+Schema+SchemaNotation")]
    class SchemaNotation: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub systemLiteral: __il::Gc<__il::Il2CppString>,
            pub pubid: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(name: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) = ".ctor";
            inst fn get_Name() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Pubid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SystemLiteral() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Pubid(value: __il::Gc<__il::Il2CppString>);
            inst fn set_SystemLiteral(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
