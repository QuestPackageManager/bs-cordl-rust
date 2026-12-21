use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XProcessingInstructionWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XProcessingInstructionWrapper", feature = "Newtonsoft+Json+Converters+XProcessingInstructionWrapper")]
    class XProcessingInstructionWrapper: crate::Newtonsoft::Json::Converters::XObjectWrapper {
        methods {
            ctor fn New(processingInstruction: __il::Gc<crate::System::Xml::Linq::XProcessingInstruction>);
            inst fn _ctor(processingInstruction: __il::Gc<crate::System::Xml::Linq::XProcessingInstruction>) = ".ctor";
            virtual(15) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ProcessingInstruction() -> __il::Gc<crate::System::Xml::Linq::XProcessingInstruction>;
            virtual(19) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
