use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+SecurityTreatAsSafeAttribute")]
cordl_type! {
    #[il2cpp("System.Security", "SecurityTreatAsSafeAttribute", feature = "System+Security+SecurityTreatAsSafeAttribute")]
    class SecurityTreatAsSafeAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
