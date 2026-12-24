use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+AsyncStreamReader")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "AsyncStreamReader", feature = "System+Diagnostics+AsyncStreamReader")]
    class AsyncStreamReader: __il::Il2CppObject {
        fields {
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub encoding: __il::Gc<crate::System::Text::Encoding>,
            pub decoder: __il::Gc<crate::System::Text::Decoder>,
            pub byteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub cancelOperation: bool,
            pub eofEvent: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub syncObject: __il::Gc<__il::Il2CppObject>,
            pub asyncReadResult: __il::Gc<crate::System::IAsyncResult>,
        }
        methods {
            inst fn CancelOperation();
            virtual(4) fn Close();
            virtual(5) fn Dispose(disposing: bool);
            inst fn WaitUtilEOF();
        }
    }
}
