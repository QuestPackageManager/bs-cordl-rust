use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsProtocol")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsProtocol", feature = "Org+BouncyCastle+Crypto+Tls+TlsProtocol")]
    class TlsProtocol: __il::Il2CppObject, contract = TlsProtocol_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCloseable,
        }
        fields {
            pub mApplicationDataQueue: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ByteQueue>,
            pub mAlertQueue: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ByteQueue>,
            pub mHandshakeQueue: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ByteQueue>,
            pub mRecordStream: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::RecordStream>,
            pub mSecureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub mTlsStream: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsStream>,
            pub mClosed: bool,
            pub mFailedWithError: bool,
            pub mAppDataReady: bool,
            pub mAppDataSplitEnabled: bool,
            pub mAppDataSplitMode: i32,
            pub mExpectedVerifyData: __il::Gc<__il::Il2CppArray<u8>>,
            pub mTlsSession: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>,
            pub mSessionParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>,
            pub mSecurityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>,
            pub mPeerCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>,
            pub mOfferedCipherSuites: __il::Gc<__il::Il2CppArray<i32>>,
            pub mOfferedCompressionMethods: __il::Gc<__il::Il2CppArray<u8>>,
            pub mClientExtensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub mServerExtensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub mConnectionState: i16,
            pub mResumedSession: bool,
            pub mReceivedChangeCipherSpec: bool,
            pub mSecureRenegotiation: bool,
            pub mAllowCertificateStatus: bool,
            pub mExpectSessionTicket: bool,
            pub mBlocking: bool,
            pub mInputBuffers: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ByteQueueStream>,
            pub mOutputBuffer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ByteQueueStream>,
        }
        consts {
            ADS_MODE_0_N: i16 = 1i16;
            ADS_MODE_0_N_FIRSTONLY: i16 = 2i16;
            ADS_MODE_1_Nsub1: i16 = 0i16;
            CS_CERTIFICATE_REQUEST: i16 = 7i16;
            CS_CERTIFICATE_STATUS: i16 = 5i16;
            CS_CERTIFICATE_VERIFY: i16 = 12i16;
            CS_CLIENT_CERTIFICATE: i16 = 10i16;
            CS_CLIENT_FINISHED: i16 = 13i16;
            CS_CLIENT_HELLO: i16 = 1i16;
            CS_CLIENT_KEY_EXCHANGE: i16 = 11i16;
            CS_CLIENT_SUPPLEMENTAL_DATA: i16 = 9i16;
            CS_END: i16 = 16i16;
            CS_SERVER_CERTIFICATE: i16 = 4i16;
            CS_SERVER_FINISHED: i16 = 15i16;
            CS_SERVER_HELLO: i16 = 2i16;
            CS_SERVER_HELLO_DONE: i16 = 8i16;
            CS_SERVER_KEY_EXCHANGE: i16 = 6i16;
            CS_SERVER_SESSION_TICKET: i16 = 14i16;
            CS_SERVER_SUPPLEMENTAL_DATA: i16 = 3i16;
            CS_START: i16 = 0i16;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+TlsProtocol+HandshakeMessage")]
            pub HandshakeMessage = crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol_HandshakeMessage;
        }
        methods {
            virtual(20) fn ApplicationDataAvailable() -> i32;
            virtual(15) fn ApplyMaxFragmentLengthExtension();
            static fn AssertEmpty(buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(18) fn BlockForHandshake();
            virtual(16) fn CheckReceivedChangeCipherSpec(expected: bool);
            virtual(17) fn CleanupHandshake();
            virtual(46) fn Close();
            virtual(29) fn CloseInput();
            virtual(19) fn CompleteHandshake();
            static fn CreateRandomBlock(useGmtUnixTime: bool, randomGenerator: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateRenegotiationInfo(renegotiated_connection: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(45) fn CreateVerifyData(isServer: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn EstablishMasterSecret(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, keyExchange: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>);
            virtual(47) fn Flush();
            virtual(32) fn GetAvailableInputBytes() -> i32;
            virtual(35) fn GetAvailableOutputBytes() -> i32;
            static fn GetCurrentPrfHash(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, handshakeHash: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>, sslSender: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetPrfAlgorithm(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, ciphersuite: i32) -> i32;
            virtual(8) fn HandleAlertMessage(alertLevel: u8, alertDescription: u8);
            virtual(9) fn HandleAlertWarningMessage(alertDescription: u8);
            virtual(10) fn HandleChangeCipherSpecMessage();
            virtual(11) fn HandleClose(user_canceled: bool);
            virtual(12) fn HandleException(alertDescription: u8, message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>);
            virtual(13) fn HandleFailure();
            abstract(14) fn HandleHandshakeMessage(_cordl_type: u8, buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(37) fn InvalidateSession();
            ctor fn New_SecureRandom2(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream_SecureRandom0(stream: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream_Stream_SecureRandom1(input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            virtual(30) fn OfferInput_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) = "OfferInput";
            virtual(31) fn OfferInput_i32_i32_1(input: __il::Gc<__il::Il2CppArray<u8>>, inputOff: i32, inputLen: i32) = "OfferInput";
            virtual(34) fn OfferOutput(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            inst fn ProcessAlertQueue();
            inst fn ProcessApplicationDataQueue();
            inst fn ProcessChangeCipherSpec(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(38) fn ProcessFinishedMessage(buf: __il::Gc<crate::System::IO::MemoryStream>);
            inst fn ProcessHandshakeQueue(queue: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ByteQueue>);
            virtual(49) fn ProcessMaxFragmentLengthExtension(clientExtensions: __il::Gc<crate::System::Collections::IDictionary>, serverExtensions: __il::Gc<crate::System::Collections::IDictionary>, alertDescription: u8) -> i16;
            inst fn ProcessRecord(protocol: u8, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(39) fn RaiseAlertFatal(alertDescription: u8, message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>);
            virtual(40) fn RaiseAlertWarning(alertDescription: u8, message: __il::Gc<__il::Il2CppString>);
            virtual(21) fn ReadApplicationData(buf: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32) -> i32;
            static fn ReadExtensions(input: __il::Gc<crate::System::IO::MemoryStream>) -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(33) fn ReadInput(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> i32;
            virtual(36) fn ReadOutput(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> i32;
            static fn ReadSupplementalDataMessage(input: __il::Gc<crate::System::IO::MemoryStream>) -> __il::Gc<crate::System::Collections::IList>;
            virtual(50) fn RefuseRenegotiation();
            virtual(22) fn SafeCheckRecordHeader(recordHeader: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(23) fn SafeReadRecord();
            virtual(24) fn SafeWriteRecord(_cordl_type: u8, buf: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32);
            virtual(41) fn SendCertificateMessage(certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(42) fn SendChangeCipherSpecMessage();
            virtual(43) fn SendFinishedMessage();
            virtual(44) fn SendSupplementalDataMessage(supplementalData: __il::Gc<crate::System::Collections::IList>);
            virtual(26) fn SetAppDataSplitMode(appDataSplitMode: i32);
            virtual(25) fn WriteData(buf: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32);
            static fn WriteExtensions(output: __il::Gc<crate::System::IO::Stream>, extensions: __il::Gc<crate::System::Collections::IDictionary>);
            virtual(27) fn WriteHandshakeMessage(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            static fn WriteSelectedExtensions(output: __il::Gc<crate::System::IO::Stream>, extensions: __il::Gc<crate::System::Collections::IDictionary>, selectEmpty: bool);
            static fn WriteSupplementalData(output: __il::Gc<crate::System::IO::Stream>, supplementalData: __il::Gc<crate::System::Collections::IList>);
            inst fn _ctor_SecureRandom2(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream_SecureRandom0(stream: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream_Stream_SecureRandom1(input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            abstract(5) fn get_Context() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>;
            abstract(6) fn get_ContextAdmin() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsContext>;
            virtual(48) fn get_IsClosed() -> bool;
            abstract(7) fn get_Peer() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPeer>;
            virtual(28) fn get_Stream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsProtocol+HandshakeMessage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsProtocol/HandshakeMessage", feature = "Org+BouncyCastle+Crypto+Tls+TlsProtocol+HandshakeMessage")]
    class TlsProtocol_HandshakeMessage: crate::System::IO::MemoryStream {
        methods {
            ctor fn New_i32_1(handshakeType: u8, length: i32);
            ctor fn New_u8_0(handshakeType: u8);
            inst fn Write(data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn WriteToRecordStream(protocol: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol>);
            inst fn _ctor_i32_1(handshakeType: u8, length: i32) = ".ctor";
            inst fn _ctor_u8_0(handshakeType: u8) = ".ctor";
        }
    }
}
