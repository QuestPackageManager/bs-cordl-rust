use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaParticle")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaParticle", feature = "System+Xml+Schema+XmlSchemaParticle")]
    class XmlSchemaParticle: crate::System::Xml::Schema::XmlSchemaAnnotated, contract = XmlSchemaParticle_Methods {
        fields {
            pub minOccurs: crate::System::Decimal,
            pub maxOccurs: crate::System::Decimal,
            pub flags: crate::System::Xml::Schema::XmlSchemaParticle_Occurs,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+XmlSchemaParticle+EmptyParticle")]
            pub EmptyParticle = crate::System::Xml::Schema::XmlSchemaParticle_EmptyParticle;
            #[cfg(feature = "System+Xml+Schema+XmlSchemaParticle+Occurs")]
            pub Occurs = crate::System::Xml::Schema::XmlSchemaParticle_Occurs;
        }
        methods {
            inst fn GetQualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_IsEmpty() -> bool;
            inst fn get_MaxOccurs() -> crate::System::Decimal;
            inst fn get_MaxOccursString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MinOccurs() -> crate::System::Decimal;
            inst fn get_MinOccursString() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_NameString() -> __il::Gc<__il::Il2CppString>;
            inst fn set_MaxOccurs(value: crate::System::Decimal);
            inst fn set_MaxOccursString(value: __il::Gc<__il::Il2CppString>);
            inst fn set_MinOccurs(value: crate::System::Decimal);
            inst fn set_MinOccursString(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaParticle+Occurs")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaParticle/Occurs")]
    enum XmlSchemaParticle_Occurs: i32 {
        Max = 2i32,
        Min = 1i32,
        None = 0i32,
    }
}
