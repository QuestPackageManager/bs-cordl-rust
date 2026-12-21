use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+AutoValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "AutoValidator", feature = "System+Xml+Schema+AutoValidator")]
    class AutoValidator: crate::System::Xml::Schema::BaseValidator {
        methods {
            virtual(6) fn CompleteValidation();
            inst fn DetectValidationType() -> crate::System::Xml::ValidationType;
            virtual(7) fn FindId(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>);
            virtual(5) fn Validate();
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>, schemaCollection: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, eventHandling: __il::Gc<crate::System::Xml::IValidationEventHandling>) = ".ctor";
            virtual(4) fn get_PreserveWhitespace() -> bool;
        }
    }
}
