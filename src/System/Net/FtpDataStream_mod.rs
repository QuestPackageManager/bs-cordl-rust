use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpDataStream")]
cordl_type! {
    #[il2cpp("System.Net", "FtpDataStream", feature = "System+Net+FtpDataStream")]
    class FtpDataStream: crate::System::IO::Stream {
        implements {
            crate::System::Net::ICloseEx,
        }
        fields {
            pub _request: __il::Gc<crate::System::Net::FtpWebRequest>,
            pub _networkStream: __il::Gc<crate::System::Net::Sockets::NetworkStream>,
            pub _writeable: bool,
            pub _readable: bool,
            pub _isFullyRead: bool,
            pub _closing: bool,
        }
        methods {
            inst fn AsyncReadCallback(ar: __il::Gc<crate::System::IAsyncResult>);
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckError();
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(ar: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(23) fn Flush();
            ctor fn New(networkStream: __il::Gc<crate::System::Net::Sockets::NetworkStream>, request: __il::Gc<crate::System::Net::FtpWebRequest>, writeOnly: crate::System::Net::TriState);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            inst fn SetSocketTimeoutOption(timeout: i32);
            inst fn System_Net_ICloseEx_CloseEx(closeState: crate::System::Net::CloseExState) = "System.Net.ICloseEx.CloseEx";
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            inst fn _ctor(networkStream: __il::Gc<crate::System::Net::Sockets::NetworkStream>, request: __il::Gc<crate::System::Net::FtpWebRequest>, writeOnly: crate::System::Net::TriState) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(10) fn get_CanTimeout() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(15) fn get_ReadTimeout() -> i32;
            virtual(17) fn get_WriteTimeout() -> i32;
            virtual(14) fn set_Position(value: i64);
            virtual(16) fn set_ReadTimeout(value: i32);
            virtual(18) fn set_WriteTimeout(value: i32);
        }
    }
}
