use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ConstraintTable")]
cordl_type! {
    #[il2cpp("System.Data", "ConstraintTable", feature = "System+Data+ConstraintTable")]
    class ConstraintTable: __il::Il2CppObject {
        fields {
            pub table: __il::Gc<crate::System::Data::DataTable>,
            pub constraint: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>,
        }
        methods {
            ctor fn New(t: __il::Gc<crate::System::Data::DataTable>, c: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>);
            inst fn _ctor(t: __il::Gc<crate::System::Data::DataTable>, c: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>) = ".ctor";
        }
    }
}
