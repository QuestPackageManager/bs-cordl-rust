use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+EventDescriptor")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "EventDescriptor", feature = "System+Runtime+Diagnostics+EventDescriptor")]
    struct EventDescriptor, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        methods {
            inst fn Equals_EventDescriptor1(other: crate::System::Runtime::Diagnostics::EventDescriptor) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(id: i32, version: u8, channel: u8, level: u8, opcode: u8, task: i32, keywords: i64) = ".ctor";
            inst fn get_Channel() -> u8;
            inst fn get_EventId() -> i32;
            inst fn get_Keywords() -> i64;
            inst fn get_Level() -> u8;
            inst fn get_Opcode() -> u8;
        }
    }
}
