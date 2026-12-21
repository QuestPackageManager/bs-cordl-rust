use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Tracing+EventAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics.Tracing", "EventAttribute", feature = "System+Diagnostics+Tracing+EventAttribute")]
    class EventAttribute: crate::System::Attribute {
        fields {
            pub _EventId_k__BackingField: i32,
            pub _Level_k__BackingField: crate::System::Diagnostics::Tracing::EventLevel,
            pub _Keywords_k__BackingField: crate::System::Diagnostics::Tracing::EventKeywords,
            pub _Message_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(eventId: i32);
            inst fn _ctor(eventId: i32) = ".ctor";
            inst fn set_EventId(value: i32);
            inst fn set_Keywords(value: crate::System::Diagnostics::Tracing::EventKeywords);
            inst fn set_Level(value: crate::System::Diagnostics::Tracing::EventLevel);
            inst fn set_Message(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
