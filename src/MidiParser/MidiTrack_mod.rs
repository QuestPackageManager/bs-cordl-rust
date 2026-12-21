use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MidiParser+MidiTrack")]
cordl_type! {
    #[il2cpp("MidiParser", "MidiTrack", feature = "MidiParser+MidiTrack")]
    class MidiTrack: __il::Il2CppObject {
        fields {
            pub Index: i32,
            pub MidiEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::MidiParser::MidiEvent>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
