use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MidiParser+MidiEvent")]
cordl_type! {
    #[il2cpp("MidiParser", "MidiEvent", feature = "MidiParser+MidiEvent")]
    struct MidiEvent {
        fields {
            pub AbsoluteTicksTime: i32,
            pub Type: u8,
            pub Arg1: i32,
            pub Arg2: i32,
            pub Arg3: i32,
        }
        methods {
            inst fn get_Channel() -> i32;
            inst fn get_MetaEventType() -> crate::MidiParser::MetaEventType;
            inst fn get_Note() -> i32;
            inst fn get_Value() -> i32;
            inst fn get_Velocity() -> i32;
        }
    }
}
