use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Tracing+EventSourceAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics.Tracing", "EventSourceAttribute", feature = "System+Diagnostics+Tracing+EventSourceAttribute")]
    class EventSourceAttribute: crate::System::Attribute {
        fields {
            pub _Guid_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_Guid(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
