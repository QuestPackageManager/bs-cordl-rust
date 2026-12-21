use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+FormatterData")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "FormatterData", feature = "System+Runtime+Remoting+FormatterData")]
    class FormatterData: crate::System::Runtime::Remoting::ProviderData {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
