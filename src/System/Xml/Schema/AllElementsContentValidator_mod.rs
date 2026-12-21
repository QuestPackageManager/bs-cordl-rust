use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+AllElementsContentValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "AllElementsContentValidator", feature = "System+Xml+Schema+AllElementsContentValidator")]
    class AllElementsContentValidator: crate::System::Xml::Schema::ContentValidator {
        fields {
            pub elements: __il::Gc<crate::System::Collections::Hashtable>,
            pub particles: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub isRequired: __il::Gc<crate::System::Xml::Schema::BitSet>,
            pub countRequired: i32,
        }
        methods {
            inst fn AddElement(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, particle: __il::Gc<__il::Il2CppObject>, isEmptiable: bool) -> bool;
            virtual(7) fn CompleteValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>) -> bool;
            virtual(8) fn ExpectedElements(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, isRequiredOnly: bool) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(9) fn ExpectedParticles(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, isRequiredOnly: bool, schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(5) fn InitValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>);
            ctor fn New(contentType: crate::System::Xml::Schema::XmlSchemaContentType, _cordl_size: i32, isEmptiable: bool);
            virtual(6) fn ValidateElement(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, context: __il::Gc<crate::System::Xml::Schema::ValidationState>, errorCode: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(contentType: crate::System::Xml::Schema::XmlSchemaContentType, _cordl_size: i32, isEmptiable: bool) = ".ctor";
            virtual(4) fn get_IsEmptiable() -> bool;
        }
    }
}
