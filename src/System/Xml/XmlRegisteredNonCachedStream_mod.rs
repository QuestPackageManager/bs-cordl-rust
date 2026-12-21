use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlRegisteredNonCachedStream")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlRegisteredNonCachedStream", feature = "System+Xml+XmlRegisteredNonCachedStream")]
    class XmlRegisteredNonCachedStream: crate::System::IO::Stream {
        fields {
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub downloadManager: __il::Gc<crate::System::Xml::XmlDownloadManager>,
            pub host: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(1) fn Finalize();
            virtual(23) fn Flush();
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, downloadManager: __il::Gc<crate::System::Xml::XmlDownloadManager>, host: __il::Gc<__il::Il2CppString>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(value: u8);
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, downloadManager: __il::Gc<crate::System::Xml::XmlDownloadManager>, host: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
