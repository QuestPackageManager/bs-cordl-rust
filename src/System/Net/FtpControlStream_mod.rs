use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpControlStream")]
cordl_type! {
    #[il2cpp("System.Net", "FtpControlStream", feature = "System+Net+FtpControlStream")]
    class FtpControlStream: crate::System::Net::CommandStream {
        fields {
            pub _dataSocket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub _passiveEndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
            pub _tlsStream: __il::Gc<crate::System::Net::TlsStream>,
            pub _bannerMessage: __il::Gc<crate::System::Text::StringBuilder>,
            pub _welcomeMessage: __il::Gc<crate::System::Text::StringBuilder>,
            pub _exitMessage: __il::Gc<crate::System::Text::StringBuilder>,
            pub _credentials: __il::Gc<crate::System::WeakReference>,
            pub _currentTypeSetting: __il::Gc<__il::Il2CppString>,
            pub _contentLength: i64,
            pub _lastModified: crate::System::DateTime,
            pub _dataHandshakeStarted: bool,
            pub _loginDirectory: __il::Gc<__il::Il2CppString>,
            pub _establishedServerDirectory: __il::Gc<__il::Il2CppString>,
            pub _requestedServerDirectory: __il::Gc<__il::Il2CppString>,
            pub _responseUri: __il::Gc<crate::System::Uri>,
            pub _loginState: crate::System::Net::FtpLoginState,
            pub StatusCode: crate::System::Net::FtpStatusCode,
            pub StatusLine: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Net+FtpControlStream+GetPathOption")]
            pub GetPathOption = crate::System::Net::FtpControlStream_GetPathOption;
        }
        methods {
            inst fn AbortConnect();
            static fn AcceptCallback(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(44) fn BuildCommandsList(req: __il::Gc<crate::System::Net::WebRequest>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::CommandStream_PipelineEntry>>>;
            virtual(46) fn CheckValid(response: __il::Gc<crate::System::Net::ResponseDescription>, validThrough: __il::ByRefMut<i32>, completeLength: __il::ByRefMut<i32>) -> bool;
            virtual(43) fn ClearState();
            static fn ConnectCallback(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn CreateFtpDataSocket(request: __il::Gc<crate::System::Net::FtpWebRequest>, templateSocket: __il::Gc<crate::System::Net::Sockets::Socket>) -> __il::Gc<crate::System::Net::Sockets::Socket>;
            inst fn CreateFtpListenerSocket(request: __il::Gc<crate::System::Net::FtpWebRequest>);
            inst fn FormatAddress(address: __il::Gc<crate::System::Net::IPAddress>, Port: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn FormatAddressV6(address: __il::Gc<crate::System::Net::IPAddress>, port: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn FormatFtpCommand(command: __il::Gc<__il::Il2CppString>, parameter: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetContentLengthFrom213Response(responseString: __il::Gc<__il::Il2CppString>) -> i64;
            inst fn GetLastModifiedFrom213Response(str: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime;
            inst fn GetLoginDirectory(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetPathInfo(pathOption: crate::System::Net::FtpControlStream_GetPathOption, uri: __il::Gc<crate::System::Uri>, path: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, directory: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, filename: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn GetPortCommandLine(request: __il::Gc<crate::System::Net::FtpWebRequest>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetPortV4(responseString: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetPortV6(responseString: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IsFtpDataStreamWriteable() -> crate::System::Net::TriState;
            ctor fn New(client: __il::Gc<crate::System::Net::Sockets::TcpClient>);
            virtual(45) fn PipelineCallback(entry: __il::Gc<crate::System::Net::CommandStream_PipelineEntry>, response: __il::Gc<crate::System::Net::ResponseDescription>, timeout: bool, stream: __il::ByRefMut<__il::Gc<crate::System::IO::Stream>>) -> crate::System::Net::CommandStream_PipelineInstruction;
            inst fn QueueOrCreateDataConection(entry: __il::Gc<crate::System::Net::CommandStream_PipelineEntry>, response: __il::Gc<crate::System::Net::ResponseDescription>, timeout: bool, stream: __il::ByRefMut<__il::Gc<crate::System::IO::Stream>>, isSocketReady: __il::ByRefMut<bool>) -> crate::System::Net::CommandStream_PipelineInstruction;
            inst fn QueueOrCreateFtpDataStream(stream: __il::ByRefMut<__il::Gc<crate::System::IO::Stream>>) -> crate::System::Net::CommandStream_PipelineInstruction;
            static fn SSLHandshakeCallback(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn TryUpdateContentLength(str: __il::Gc<__il::Il2CppString>);
            inst fn TryUpdateResponseUri(str: __il::Gc<__il::Il2CppString>, request: __il::Gc<crate::System::Net::FtpWebRequest>);
            inst fn _ctor(client: __il::Gc<crate::System::Net::Sockets::TcpClient>) = ".ctor";
            inst fn get_BannerMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ContentLength() -> i64;
            inst fn get_Credentials() -> __il::Gc<crate::System::Net::NetworkCredential>;
            inst fn get_ExitMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LastModified() -> crate::System::DateTime;
            inst fn get_ResponseUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_WelcomeMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Credentials(value: __il::Gc<crate::System::Net::NetworkCredential>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+FtpControlStream+GetPathOption")]
cordl_type! {
    #[il2cpp("System.Net", "FtpControlStream/GetPathOption")]
    enum FtpControlStream_GetPathOption: i32 {
        AssumeFilename = 1i32,
        AssumeNoFilename = 2i32,
        Normal = 0i32,
    }
}
