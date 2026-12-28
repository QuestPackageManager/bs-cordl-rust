use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+EventDescriptor")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "EventDescriptor", feature = "System+Runtime+Diagnostics+EventDescriptor")]
    struct EventDescriptor, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn m_id, set_m_id: u16 = 0x0;
            safe fn m_version, set_m_version: u8 = 0x2;
            safe fn m_channel, set_m_channel: u8 = 0x3;
            safe fn m_level, set_m_level: u8 = 0x4;
            safe fn m_opcode, set_m_opcode: u8 = 0x5;
            safe fn m_task, set_m_task: u16 = 0x6;
            safe fn m_keywords, set_m_keywords: i64 = 0x8;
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
