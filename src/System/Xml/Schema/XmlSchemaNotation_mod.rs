use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaNotation")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaNotation", feature = "System+Xml+Schema+XmlSchemaNotation")]
    class XmlSchemaNotation: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub publicId: __il::Gc<__il::Il2CppString>,
            pub systemId: __il::Gc<__il::Il2CppString>,
            pub qname: __il::Gc<crate::System::Xml::XmlQualifiedName>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_NameAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Public() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_System() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn set_NameAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Public(value: __il::Gc<__il::Il2CppString>);
            inst fn set_QualifiedName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_System(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
