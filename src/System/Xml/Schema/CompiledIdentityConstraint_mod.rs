use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+CompiledIdentityConstraint")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "CompiledIdentityConstraint", feature = "System+Xml+Schema+CompiledIdentityConstraint")]
    class CompiledIdentityConstraint: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub role: crate::System::Xml::Schema::CompiledIdentityConstraint_ConstraintRole,
            pub selector: __il::Gc<crate::System::Xml::Schema::Asttree>,
            pub fields: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::Asttree>>>,
            pub refer: __il::Gc<crate::System::Xml::XmlQualifiedName>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+CompiledIdentityConstraint+ConstraintRole")]
            pub ConstraintRole = crate::System::Xml::Schema::CompiledIdentityConstraint_ConstraintRole;
        }
        methods {
            ctor fn New_0();
            ctor fn New_XmlSchemaIdentityConstraint_XmlNamespaceManager1(constraint: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>, nsmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlSchemaIdentityConstraint_XmlNamespaceManager1(constraint: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>, nsmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>) = ".ctor";
            inst fn get_Fields() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::Asttree>>>;
            inst fn get_Role() -> crate::System::Xml::Schema::CompiledIdentityConstraint_ConstraintRole;
            inst fn get_Selector() -> __il::Gc<crate::System::Xml::Schema::Asttree>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+CompiledIdentityConstraint+ConstraintRole")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "CompiledIdentityConstraint/ConstraintRole")]
    enum CompiledIdentityConstraint_ConstraintRole: i32 {
        Key = 1i32,
        Keyref = 2i32,
        Unique = 0i32,
    }
}
