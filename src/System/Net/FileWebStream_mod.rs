use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FileWebStream")]
cordl_type! {
    #[il2cpp("System.Net", "FileWebStream", feature = "System+Net+FileWebStream")]
    class FileWebStream: crate::System::IO::FileStream {
        implements {
            crate::System::Net::ICloseEx,
        }
        fields {
            pub m_request: __il::Gc<crate::System::Net::FileWebRequest>,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckError();
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(ar: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(ar: __il::Gc<crate::System::IAsyncResult>);
            ctor fn New_FileWebRequest_Il2CppString_FileMode_FileAccess_FileShare0(request: __il::Gc<crate::System::Net::FileWebRequest>, path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, sharing: crate::System::IO::FileShare);
            ctor fn New_i32__cordl_bool1(request: __il::Gc<crate::System::Net::FileWebRequest>, path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, sharing: crate::System::IO::FileShare, length: i32, _cordl_async: bool);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32;
            inst fn System_Net_ICloseEx_CloseEx(closeState: crate::System::Net::CloseExState) = "System.Net.ICloseEx.CloseEx";
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            inst fn _ctor_FileWebRequest_Il2CppString_FileMode_FileAccess_FileShare0(request: __il::Gc<crate::System::Net::FileWebRequest>, path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, sharing: crate::System::IO::FileShare) = ".ctor";
            inst fn _ctor_i32__cordl_bool1(request: __il::Gc<crate::System::Net::FileWebRequest>, path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, sharing: crate::System::IO::FileShare, length: i32, _cordl_async: bool) = ".ctor";
        }
    }
}
