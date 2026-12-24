use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdParserAdapterWithValidation")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdParserAdapterWithValidation", feature = "System+Xml+IDtdParserAdapterWithValidation")]
    interface IDtdParserAdapterWithValidation, contract = IDtdParserAdapterWithValidation_Methods {
        implements {
            crate::System::Xml::IDtdParserAdapter,
        }
        methods {
            virtual(0) fn get_DtdValidation() -> bool;
            virtual(1) fn get_ValidationEventHandling() -> __il::Gc<crate::System::Xml::IValidationEventHandling>;
        }
    }
}
