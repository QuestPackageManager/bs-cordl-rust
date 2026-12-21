use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ConstraintStruct")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ConstraintStruct", feature = "System+Xml+Schema+ConstraintStruct")]
    class ConstraintStruct: __il::Il2CppObject {
        fields {
            pub constraint: __il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>,
            pub axisSelector: __il::Gc<crate::System::Xml::Schema::SelectorActiveAxis>,
            pub axisFields: __il::Gc<crate::System::Collections::ArrayList>,
            pub qualifiedTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub keyrefTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub tableDim: i32,
        }
        methods {
            ctor fn New(constraint: __il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>);
            inst fn _ctor(constraint: __il::Gc<crate::System::Xml::Schema::CompiledIdentityConstraint>) = ".ctor";
            inst fn get_TableDim() -> i32;
        }
    }
}
