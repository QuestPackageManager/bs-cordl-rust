use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+RestrictionFacets")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "RestrictionFacets", feature = "System+Xml+Schema+RestrictionFacets")]
    class RestrictionFacets: __il::Il2CppObject {
        fields {
            pub Length: i32,
            pub MinLength: i32,
            pub MaxLength: i32,
            pub Patterns: __il::Gc<crate::System::Collections::ArrayList>,
            pub Enumeration: __il::Gc<crate::System::Collections::ArrayList>,
            pub WhiteSpace: crate::System::Xml::Schema::XmlSchemaWhiteSpace,
            pub MaxInclusive: __il::Gc<__il::Il2CppObject>,
            pub MaxExclusive: __il::Gc<__il::Il2CppObject>,
            pub MinInclusive: __il::Gc<__il::Il2CppObject>,
            pub MinExclusive: __il::Gc<__il::Il2CppObject>,
            pub TotalDigits: i32,
            pub FractionDigits: i32,
            pub Flags: crate::System::Xml::Schema::RestrictionFlags,
            pub FixedFlags: crate::System::Xml::Schema::RestrictionFlags,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
