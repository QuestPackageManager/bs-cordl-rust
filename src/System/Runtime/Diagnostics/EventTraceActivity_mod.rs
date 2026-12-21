use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+EventTraceActivity")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "EventTraceActivity", feature = "System+Runtime+Diagnostics+EventTraceActivity")]
    class EventTraceActivity: __il::Il2CppObject {
        fields {
            pub ActivityId: crate::System::Guid,
        }
    }
}
