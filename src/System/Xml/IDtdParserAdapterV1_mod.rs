use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdParserAdapterV1")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdParserAdapterV1", feature = "System+Xml+IDtdParserAdapterV1")]
    interface IDtdParserAdapterV1, contract = IDtdParserAdapterV1_Methods {
        implements {
            crate::System::Xml::IDtdParserAdapter,
            crate::System::Xml::IDtdParserAdapterWithValidation,
        }
        methods {
            virtual(2) fn get_Namespaces() -> bool;
            virtual(1) fn get_Normalization() -> bool;
            virtual(0) fn get_V1CompatibilityMode() -> bool;
        }
    }
}
