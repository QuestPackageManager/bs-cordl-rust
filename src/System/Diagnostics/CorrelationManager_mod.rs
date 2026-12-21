use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+CorrelationManager")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "CorrelationManager", feature = "System+Diagnostics+CorrelationManager")]
    class CorrelationManager: __il::Il2CppObject {
        methods {
            inst fn GetLogicalOperationStack() -> __il::Gc<crate::System::Collections::Stack>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_LogicalOperationStack() -> __il::Gc<crate::System::Collections::Stack>;
        }
    }
}
