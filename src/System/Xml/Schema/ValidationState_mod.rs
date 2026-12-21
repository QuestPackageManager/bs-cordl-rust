use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ValidationState")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ValidationState", feature = "System+Xml+Schema+ValidationState")]
    class ValidationState: __il::Il2CppObject {
        fields {
            pub IsNill: bool,
            pub IsDefault: bool,
            pub NeedValidateChildren: bool,
            pub CheckRequiredAttribute: bool,
            pub ValidationSkipped: bool,
            pub ProcessContents: crate::System::Xml::Schema::XmlSchemaContentProcessing,
            pub Validity: crate::System::Xml::Schema::XmlSchemaValidity,
            pub ElementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>,
            pub ElementDeclBeforeXsi: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>,
            pub LocalName: __il::Gc<__il::Il2CppString>,
            pub Namespace: __il::Gc<__il::Il2CppString>,
            pub Constr: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::ConstraintStruct>>>,
            pub CurrentState: crate::System::Xml::Schema::StateUnion,
            pub HasMatched: bool,
            pub CurPos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>,
            pub AllElementsSet: __il::Gc<crate::System::Xml::Schema::BitSet>,
            pub RunningPositions: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::RangePositionInfo>>,
            pub TooComplex: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
