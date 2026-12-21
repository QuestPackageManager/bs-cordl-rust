use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaIdentityConstraint")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaIdentityConstraint", feature = "System+Xml+Schema+XmlSchemaIdentityConstraint")]
    class XmlSchemaIdentityConstraint: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub selector: __il::Gc<crate::System::Xml::Schema::XmlSchemaXPath>,
            pub fields: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub qualifiedName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub compiledConstraint: __il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>,
        }
        methods {
            ctor fn New();
            inst fn SetQualifiedName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor() = ".ctor";
            inst fn get_CompiledConstraint() -> __il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>;
            inst fn get_Fields() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_NameAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Selector() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaXPath>;
            inst fn set_CompiledConstraint(value: __il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn set_NameAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Selector(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaXPath>);
        }
    }
}
