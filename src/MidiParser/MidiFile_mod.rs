use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MidiParser+MidiFile")]
cordl_type! {
    #[il2cpp("MidiParser", "MidiFile", feature = "MidiParser+MidiFile")]
    class MidiFile: __il::Il2CppObject {
        fields {
            pub format: i32,
            pub ticksPerQuarterNote: i32,
            pub tracks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::MidiParser::MidiTrack>>>,
            pub tracksCount: i32,
        }
        types {
            #[cfg(feature = "MidiParser+MidiFile+Reader")]
            pub Reader = crate::MidiParser::MidiFile_Reader;
        }
        methods {
            ctor fn New_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString0(path: __il::Gc<__il::Il2CppString>);
            static fn ParseMetaEvent(data: __il::Gc<__il::Il2CppArray<u8>>, position: __il::ByRefMut<i32>, metaEventType: u8, data1: __il::ByRefMut<i32>, data2: __il::ByRefMut<i32>) -> bool;
            static fn ParseTrack(index: i32, data: __il::Gc<__il::Il2CppArray<u8>>, position: __il::ByRefMut<i32>) -> __il::Gc<crate::MidiParser::MidiTrack>;
            inst fn _ctor_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString0(path: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MidiParser+MidiFile+Reader")]
cordl_type! {
    #[il2cpp("MidiParser", "MidiFile/Reader", feature = "MidiParser+MidiFile+Reader")]
    class MidiFile_Reader: __il::Il2CppObject {
        methods {
            static fn Read16(data: __il::Gc<__il::Il2CppArray<u8>>, i: __il::ByRefMut<i32>) -> i32;
            static fn Read32(data: __il::Gc<__il::Il2CppArray<u8>>, i: __il::ByRefMut<i32>) -> i32;
            static fn Read8(data: __il::Gc<__il::Il2CppArray<u8>>, i: __il::ByRefMut<i32>) -> u8;
            static fn ReadAllBytesFromStream(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadString(data: __il::Gc<__il::Il2CppArray<u8>>, i: __il::ByRefMut<i32>, length: i32) -> __il::Gc<__il::Il2CppString>;
            static fn ReadVarInt(data: __il::Gc<__il::Il2CppArray<u8>>, i: __il::ByRefMut<i32>) -> i32;
        }
    }
}
