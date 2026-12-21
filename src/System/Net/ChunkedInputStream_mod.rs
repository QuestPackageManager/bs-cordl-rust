use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ChunkedInputStream")]
cordl_type! {
    #[il2cpp("System.Net", "ChunkedInputStream", feature = "System+Net+ChunkedInputStream")]
    class ChunkedInputStream: crate::System::Net::RequestStream {
        fields {
            pub disposed: bool,
            pub decoder: __il::Gc<crate::System::Net::MonoChunkParser>,
            pub context: __il::Gc<crate::System::Net::HttpListenerContext>,
            pub no_more_data: bool,
        }
        types {
            #[cfg(feature = "System+Net+ChunkedInputStream+ReadBufferState")]
            pub ReadBufferState = crate::System::Net::ChunkedInputStream_ReadBufferState;
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(21) fn Close();
            virtual(26) fn EndRead(ares: __il::Gc<crate::System::IAsyncResult>) -> i32;
            ctor fn New(context: __il::Gc<crate::System::Net::HttpListenerContext>, stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            inst fn OnRead(base_ares: __il::Gc<crate::System::IAsyncResult>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn _ctor(context: __il::Gc<crate::System::Net::HttpListenerContext>, stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+ChunkedInputStream+ReadBufferState")]
cordl_type! {
    #[il2cpp("System.Net", "ChunkedInputStream/ReadBufferState", feature = "System+Net+ChunkedInputStream+ReadBufferState")]
    class ChunkedInputStream_ReadBufferState: __il::Il2CppObject {
        fields {
            pub Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub Offset: i32,
            pub Count: i32,
            pub InitialCount: i32,
            pub Ares: __il::Gc<crate::System::Net::HttpStreamAsyncResult>,
        }
        methods {
            ctor fn New(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, ares: __il::Gc<crate::System::Net::HttpStreamAsyncResult>);
            inst fn _ctor(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, ares: __il::Gc<crate::System::Net::HttpStreamAsyncResult>) = ".ctor";
        }
    }
}
