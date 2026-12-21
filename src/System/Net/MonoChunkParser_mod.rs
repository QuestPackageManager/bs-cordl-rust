use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+MonoChunkParser")]
cordl_type! {
    #[il2cpp("System.Net", "MonoChunkParser", feature = "System+Net+MonoChunkParser")]
    class MonoChunkParser: __il::Il2CppObject {
        fields {
            pub headers: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub chunkSize: i32,
            pub chunkRead: i32,
            pub totalWritten: i32,
            pub state: crate::System::Net::MonoChunkParser_State,
            pub saved: __il::Gc<crate::System::Text::StringBuilder>,
            pub sawCR: bool,
            pub gotit: bool,
            pub trailerState: i32,
            pub chunks: __il::Gc<crate::System::Collections::ArrayList>,
        }
        types {
            #[cfg(feature = "System+Net+MonoChunkParser+Chunk")]
            pub Chunk = crate::System::Net::MonoChunkParser_Chunk;
            #[cfg(feature = "System+Net+MonoChunkParser+State")]
            pub State = crate::System::Net::MonoChunkParser_State;
        }
        methods {
            inst fn GetChunkSize(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, _cordl_size: i32) -> crate::System::Net::MonoChunkParser_State;
            inst fn InternalWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, _cordl_size: i32);
            ctor fn New(headers: __il::Gc<crate::System::Net::WebHeaderCollection>);
            inst fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32;
            inst fn ReadBody(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, _cordl_size: i32) -> crate::System::Net::MonoChunkParser_State;
            inst fn ReadCRLF(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, _cordl_size: i32) -> crate::System::Net::MonoChunkParser_State;
            inst fn ReadFromChunks(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32;
            inst fn ReadTrailer(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, _cordl_size: i32) -> crate::System::Net::MonoChunkParser_State;
            static fn RemoveChunkExtension(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ThrowProtocolViolation(message: __il::Gc<__il::Il2CppString>);
            inst fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            inst fn _ctor(headers: __il::Gc<crate::System::Net::WebHeaderCollection>) = ".ctor";
            inst fn get_ChunkLeft() -> i32;
            inst fn get_DataAvailable() -> bool;
            inst fn get_WantMore() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+MonoChunkParser+Chunk")]
cordl_type! {
    #[il2cpp("System.Net", "MonoChunkParser/Chunk", feature = "System+Net+MonoChunkParser+Chunk")]
    class MonoChunkParser_Chunk: __il::Il2CppObject {
        fields {
            pub Bytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub Offset: i32,
        }
        methods {
            ctor fn New(chunk: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32;
            inst fn _ctor(chunk: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+MonoChunkParser+State")]
cordl_type! {
    #[il2cpp("System.Net", "MonoChunkParser/State")]
    enum MonoChunkParser_State: i32 {
        Body = 2i32,
        BodyFinished = 3i32,
        None = 0i32,
        PartialSize = 1i32,
        Trailer = 4i32,
    }
}
