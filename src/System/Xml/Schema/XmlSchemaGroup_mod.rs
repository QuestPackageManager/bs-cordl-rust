use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaGroup")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaGroup", feature = "System+Xml+Schema+XmlSchemaGroup")]
    class XmlSchemaGroup: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>,
            pub canonicalParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>,
            pub qname: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub redefined: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>,
            pub selfReferenceCount: i32,
        }
        methods {
            virtual(13) fn Clone_0() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject> = "Clone";
            inst fn Clone_XmlSchema1(parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject> = "Clone";
            ctor fn New();
            inst fn SetQualifiedName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor() = ".ctor";
            inst fn get_CanonicalParticle() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_NameAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Particle() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>;
            inst fn get_QualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Redefined() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>;
            inst fn get_SelfReferenceCount() -> i32;
            inst fn set_CanonicalParticle(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn set_NameAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Particle(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>);
            inst fn set_Redefined(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn set_SelfReferenceCount(value: i32);
        }
    }
}
