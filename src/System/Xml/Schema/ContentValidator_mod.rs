use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ContentValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ContentValidator", feature = "System+Xml+Schema+ContentValidator")]
    class ContentValidator: __il::Il2CppObject {
        fields {
            pub contentType: crate::System::Xml::Schema::XmlSchemaContentType,
            pub isOpen: bool,
            pub isEmptiable: bool,
        }
        methods {
            static fn AddParticleToExpected_XmlSchemaParticle_XmlSchemaSet_ArrayList0(p: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>, particles: __il::Gc<crate::System::Collections::ArrayList>) = "AddParticleToExpected";
            static fn AddParticleToExpected__cordl_bool1(p: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>, particles: __il::Gc<crate::System::Collections::ArrayList>, global: bool) = "AddParticleToExpected";
            virtual(7) fn CompleteValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>) -> bool;
            virtual(8) fn ExpectedElements(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, isRequiredOnly: bool) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(9) fn ExpectedParticles(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, isRequiredOnly: bool, schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(5) fn InitValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>);
            ctor fn New_XmlSchemaContentType0(contentType: crate::System::Xml::Schema::XmlSchemaContentType);
            ctor fn New__cordl_bool__cordl_bool1(contentType: crate::System::Xml::Schema::XmlSchemaContentType, isOpen: bool, isEmptiable: bool);
            virtual(6) fn ValidateElement(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, context: __il::Gc<crate::System::Xml::Schema::ValidationState>, errorCode: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_XmlSchemaContentType0(contentType: crate::System::Xml::Schema::XmlSchemaContentType) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool1(contentType: crate::System::Xml::Schema::XmlSchemaContentType, isOpen: bool, isEmptiable: bool) = ".ctor";
            inst fn get_ContentType() -> crate::System::Xml::Schema::XmlSchemaContentType;
            virtual(4) fn get_IsEmptiable() -> bool;
            inst fn get_IsOpen() -> bool;
            inst fn get_PreserveWhitespace() -> bool;
            inst fn set_IsOpen(value: bool);
        }
    }
}
