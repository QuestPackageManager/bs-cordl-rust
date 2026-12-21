use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+LanguageDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "LanguageDataContract", feature = "System+Runtime+Serialization+LanguageDataContract")]
    class LanguageDataContract: crate::System::Runtime::Serialization::StringDataContract {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
