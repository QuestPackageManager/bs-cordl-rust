use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+MobileAuthenticatedStream")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MobileAuthenticatedStream", feature = "Mono+Net+Security+MobileAuthenticatedStream")]
    class MobileAuthenticatedStream: crate::System::Net::Security::AuthenticatedStream, contract = MobileAuthenticatedStream_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub xobileTlsContext: __il::Gc<crate::Mono::Net::Security::MobileTlsContext>,
            pub lastException: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
            pub asyncHandshakeRequest: __il::Gc<crate::Mono::Net::Security::AsyncProtocolRequest>,
            pub asyncReadRequest: __il::Gc<crate::Mono::Net::Security::AsyncProtocolRequest>,
            pub asyncWriteRequest: __il::Gc<crate::Mono::Net::Security::AsyncProtocolRequest>,
            pub readBuffer: __il::Gc<crate::Mono::Net::Security::BufferOffsetSize2>,
            pub writeBuffer: __il::Gc<crate::Mono::Net::Security::BufferOffsetSize2>,
            pub ioLock: __il::Gc<__il::Il2CppObject>,
            pub closeRequested: i32,
            pub shutdown: bool,
            pub operation: crate::Mono::Net::Security::MobileAuthenticatedStream_Operation,
            pub _SslStream_k__BackingField: __il::Gc<crate::System::Net::Security::SslStream>,
            pub _Settings_k__BackingField: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>,
            pub _Provider_k__BackingField: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>,
            pub _TargetHost_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _cordl_ID: i32,
        }
        types {
            #[cfg(feature = "Mono+Net+Security+MobileAuthenticatedStream+Operation")]
            pub Operation = crate::Mono::Net::Security::MobileAuthenticatedStream_Operation;
            #[cfg(feature = "Mono+Net+Security+MobileAuthenticatedStream+OperationType")]
            pub OperationType = crate::Mono::Net::Security::MobileAuthenticatedStream_OperationType;
        }
        methods {
            inst fn AuthenticateAsClient(targetHost: __il::Gc<__il::Il2CppString>, clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, enabledSslProtocols: crate::System::Security::Authentication::SslProtocols, checkCertificateRevocation: bool);
            inst fn AuthenticateAsClientAsync(targetHost: __il::Gc<__il::Il2CppString>, clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, enabledSslProtocols: crate::System::Security::Authentication::SslProtocols, checkCertificateRevocation: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn AuthenticateAsServer(serverCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, clientCertificateRequired: bool, enabledSslProtocols: crate::System::Security::Authentication::SslProtocols, checkCertificateRevocation: bool);
            inst fn CheckThrow(authSuccessCheck: bool, shutdownCheck: bool);
            abstract(45) fn CreateContext(options: __il::Gc<crate::Mono::Net::Security::MonoSslAuthenticationOptions>) -> __il::Gc<crate::Mono::Net::Security::MobileTlsContext>;
            virtual(22) fn Dispose(disposing: bool);
            virtual(23) fn Flush();
            static fn GetIOException(e: __il::Gc<crate::System::Exception>, message: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn GetInternalError() -> __il::Gc<crate::System::Exception>;
            static fn GetInvalidNestedCallException() -> __il::Gc<crate::System::Exception>;
            static fn GetSSPIException(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
            inst fn InnerRead(sync: bool, requestedSize: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn InnerWrite(sync: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InternalRead_AsyncProtocolRequest_BufferOffsetSize_Il2CppArray_i32_i32_1(asyncRequest: __il::Gc<crate::Mono::Net::Security::AsyncProtocolRequest>, internalBuffer: __il::Gc<crate::Mono::Net::Security::BufferOffsetSize>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> crate::System::ValueTuple_2<i32, bool> = "InternalRead";
            inst fn InternalRead_Il2CppArray_i32_i32_ByRefMut0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, outWantMore: __il::ByRefMut<bool>) -> i32 = "InternalRead";
            inst fn InternalWrite_AsyncProtocolRequest_BufferOffsetSize2_Il2CppArray_i32_i32_1(asyncRequest: __il::Gc<crate::Mono::Net::Security::AsyncProtocolRequest>, internalBuffer: __il::Gc<crate::Mono::Net::Security::BufferOffsetSize2>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> bool = "InternalWrite";
            inst fn InternalWrite_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> bool = "InternalWrite";
            ctor fn New(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, owner: __il::Gc<crate::System::Net::Security::SslStream>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>, provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>);
            inst fn ProcessAuthentication(runSynchronously: bool, options: __il::Gc<crate::Mono::Net::Security::MonoSslAuthenticationOptions>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ProcessHandshake(status: crate::Mono::Net::Security::AsyncOperationStatus, renegotiate: bool) -> crate::Mono::Net::Security::AsyncOperationStatus;
            inst fn ProcessRead(userBuffer: __il::Gc<crate::Mono::Net::Security::BufferOffsetSize>) -> crate::System::ValueTuple_2<i32, bool>;
            inst fn ProcessWrite(userBuffer: __il::Gc<crate::Mono::Net::Security::BufferOffsetSize>) -> crate::System::ValueTuple_2<i32, bool>;
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(27) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SetException(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>;
            virtual(34) fn SetLength(value: i64);
            inst fn StartOperation(_cordl_type: crate::Mono::Net::Security::MobileAuthenticatedStream_OperationType, asyncRequest: __il::Gc<crate::Mono::Net::Security::AsyncProtocolRequest>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(31) fn WriteAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _InnerWrite_b__67_0() = "<InnerWrite>b__67_0";
            inst fn _ctor(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, owner: __il::Gc<crate::System::Net::Security::SslStream>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>, provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(10) fn get_CanTimeout() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            inst fn get_InternalLocalCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            virtual(42) fn get_IsAuthenticated() -> bool;
            virtual(12) fn get_Length() -> i64;
            inst fn get_LocalCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            virtual(13) fn get_Position() -> i64;
            inst fn get_Provider() -> __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>;
            virtual(15) fn get_ReadTimeout() -> i32;
            inst fn get_Settings() -> __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>;
            inst fn get_SslStream() -> __il::Gc<crate::System::Net::Security::SslStream>;
            inst fn get_TargetHost() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_WriteTimeout() -> i32;
            virtual(14) fn set_Position(value: i64);
            virtual(16) fn set_ReadTimeout(value: i32);
            inst fn set_TargetHost(value: __il::Gc<__il::Il2CppString>);
            virtual(18) fn set_WriteTimeout(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Net+Security+MobileAuthenticatedStream+Operation")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MobileAuthenticatedStream/Operation")]
    enum MobileAuthenticatedStream_Operation: i32 {
        Authenticated = 2i32,
        Close = 6i32,
        Handshake = 1i32,
        None = 0i32,
        Read = 4i32,
        Renegotiate = 3i32,
        Write = 5i32,
    }
}
#[cfg(feature = "cordl_class_Mono+Net+Security+MobileAuthenticatedStream+OperationType")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MobileAuthenticatedStream/OperationType")]
    enum MobileAuthenticatedStream_OperationType: i32 {
        Read = 0i32,
        Renegotiate = 2i32,
        Shutdown = 3i32,
        Write = 1i32,
    }
}
