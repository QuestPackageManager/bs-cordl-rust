use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpWebResponse")]
cordl_type! {
    #[il2cpp("System.Net", "FtpWebResponse", feature = "System+Net+FtpWebResponse")]
    class FtpWebResponse: crate::System::Net::WebResponse {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _responseStream: __il::Gc<crate::System::IO::Stream>,
            pub _contentLength: i64,
            pub _responseUri: __il::Gc<crate::System::Uri>,
            pub _statusCode: crate::System::Net::FtpStatusCode,
            pub _statusLine: __il::Gc<__il::Il2CppString>,
            pub _ftpRequestHeaders: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub _lastModified: crate::System::DateTime,
            pub _bannerMessage: __il::Gc<__il::Il2CppString>,
            pub _welcomeMessage: __il::Gc<__il::Il2CppString>,
            pub _exitMessage: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Net+FtpWebResponse+EmptyStream")]
            pub EmptyStream = crate::System::Net::FtpWebResponse_EmptyStream;
        }
        methods {
            virtual(9) fn Close();
            virtual(12) fn GetResponseStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New(responseStream: __il::Gc<crate::System::IO::Stream>, contentLength: i64, responseUri: __il::Gc<crate::System::Uri>, statusCode: crate::System::Net::FtpStatusCode, statusLine: __il::Gc<__il::Il2CppString>, lastModified: crate::System::DateTime, bannerMessage: __il::Gc<__il::Il2CppString>, welcomeMessage: __il::Gc<__il::Il2CppString>, exitMessage: __il::Gc<__il::Il2CppString>);
            inst fn SetResponseStream(stream: __il::Gc<crate::System::IO::Stream>);
            inst fn UpdateStatus(statusCode: crate::System::Net::FtpStatusCode, statusLine: __il::Gc<__il::Il2CppString>, exitMessage: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(responseStream: __il::Gc<crate::System::IO::Stream>, contentLength: i64, responseUri: __il::Gc<crate::System::Uri>, statusCode: crate::System::Net::FtpStatusCode, statusLine: __il::Gc<__il::Il2CppString>, lastModified: crate::System::DateTime, bannerMessage: __il::Gc<__il::Il2CppString>, welcomeMessage: __il::Gc<__il::Il2CppString>, exitMessage: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(14) fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            virtual(13) fn get_ResponseUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_StatusCode() -> crate::System::Net::FtpStatusCode;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+FtpWebResponse+EmptyStream")]
cordl_type! {
    #[il2cpp("System.Net", "FtpWebResponse/EmptyStream", feature = "System+Net+FtpWebResponse+EmptyStream")]
    class FtpWebResponse_EmptyStream: crate::System::IO::MemoryStream {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
