use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MidiParser+MetaEventType")]
cordl_type! {
    #[il2cpp("MidiParser", "MetaEventType")]
    enum MetaEventType: u8 {
        Tempo = 81u8,
    }
}
