use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+DfaContentValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "DfaContentValidator", feature = "System+Xml+Schema+DfaContentValidator")]
    class DfaContentValidator: crate::System::Xml::Schema::ContentValidator {
        fields {
            pub transitionTable: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>,
            pub symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>,
        }
        methods {
            virtual(7) fn CompleteValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>) -> bool;
            virtual(8) fn ExpectedElements(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, isRequiredOnly: bool) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(9) fn ExpectedParticles(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, isRequiredOnly: bool, schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(5) fn InitValidation(context: __il::Gc<crate::System::Xml::Schema::ValidationState>);
            ctor fn New(transitionTable: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, contentType: crate::System::Xml::Schema::XmlSchemaContentType, isOpen: bool, isEmptiable: bool);
            virtual(6) fn ValidateElement(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, context: __il::Gc<crate::System::Xml::Schema::ValidationState>, errorCode: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(transitionTable: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, contentType: crate::System::Xml::Schema::XmlSchemaContentType, isOpen: bool, isEmptiable: bool) = ".ctor";
        }
    }
}
