use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+RecordStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "RecordStream", feature = "Org+BouncyCastle+Crypto+Tls+RecordStream")]
    class RecordStream: __il::Il2CppObject {
        fields {
            pub mHandler: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol>,
            pub mInput: __il::Gc<crate::System::IO::Stream>,
            pub mOutput: __il::Gc<crate::System::IO::Stream>,
            pub mPendingCompression: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCompression>,
            pub mReadCompression: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCompression>,
            pub mWriteCompression: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCompression>,
            pub mPendingCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>,
            pub mReadCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>,
            pub mWriteCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>,
            pub mReadSeqNo: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::RecordStream_SequenceNumber>,
            pub mWriteSeqNo: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::RecordStream_SequenceNumber>,
            pub mBuffer: __il::Gc<crate::System::IO::MemoryStream>,
            pub mHandshakeHash: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>,
            pub mHandshakeHashUpdater: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream>,
            pub mReadVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>,
            pub mWriteVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>,
            pub mRestrictReadVersion: bool,
            pub mPlaintextLimit: i32,
            pub mCompressedLimit: i32,
            pub mCiphertextLimit: i32,
        }
        consts {
            DEFAULT_PLAINTEXT_LIMIT: i32 = 16384i32;
            TLS_HEADER_LENGTH_OFFSET: i32 = 3i32;
            TLS_HEADER_SIZE: i32 = 5i32;
            TLS_HEADER_TYPE_OFFSET: i32 = 0i32;
            TLS_HEADER_VERSION_OFFSET: i32 = 1i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+RecordStream+HandshakeHashUpdateStream")]
            pub HandshakeHashUpdateStream = crate::Org::BouncyCastle::Crypto::Tls::RecordStream_HandshakeHashUpdateStream;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+RecordStream+SequenceNumber")]
            pub SequenceNumber = crate::Org::BouncyCastle::Crypto::Tls::RecordStream_SequenceNumber;
        }
        methods {
            static fn CheckLength(length: i32, limit: i32, alertDescription: u8);
            virtual(15) fn CheckRecordHeader(recordHeader: __il::Gc<__il::Il2CppArray<u8>>);
            static fn CheckType(_cordl_type: u8, alertDescription: u8);
            virtual(17) fn DecodeAndVerify(_cordl_type: u8, input: __il::Gc<crate::System::IO::Stream>, len: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(14) fn FinaliseHandshake();
            virtual(24) fn Flush();
            inst fn GetBufferContents() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(5) fn GetPlaintextLimit() -> i32;
            virtual(4) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            ctor fn New(handler: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol>, input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>);
            virtual(19) fn NotifyHelloComplete();
            virtual(22) fn PrepareToFinish() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>;
            virtual(16) fn ReadRecord() -> bool;
            virtual(13) fn ReceivedReadCipherSpec();
            virtual(23) fn SafeClose();
            virtual(12) fn SentWriteCipherSpec();
            virtual(11) fn SetPendingConnectionState(tlsCompression: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCompression>, tlsCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>);
            virtual(6) fn SetPlaintextLimit(plaintextLimit: i32);
            virtual(10) fn SetRestrictReadVersion(enabled: bool);
            virtual(9) fn SetWriteVersion(writeVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            virtual(18) fn WriteRecord(_cordl_type: u8, plaintext: __il::Gc<__il::Il2CppArray<u8>>, plaintextOffset: i32, plaintextLength: i32);
            inst fn _ctor(handler: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol>, input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            virtual(20) fn get_HandshakeHash() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>;
            virtual(21) fn get_HandshakeHashUpdater() -> __il::Gc<crate::System::IO::Stream>;
            virtual(7) fn get_ReadVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(8) fn set_ReadVersion(value: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+RecordStream+HandshakeHashUpdateStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "RecordStream/HandshakeHashUpdateStream", feature = "Org+BouncyCastle+Crypto+Tls+RecordStream+HandshakeHashUpdateStream")]
    class RecordStream_HandshakeHashUpdateStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub mOuter: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::RecordStream>,
        }
        methods {
            ctor fn New(mOuter: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::RecordStream>);
            virtual(38) fn Write(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            inst fn _ctor(mOuter: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::RecordStream>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+RecordStream+SequenceNumber")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "RecordStream/SequenceNumber", feature = "Org+BouncyCastle+Crypto+Tls+RecordStream+SequenceNumber")]
    class RecordStream_SequenceNumber: __il::Il2CppObject {
        fields {
            pub value: i64,
            pub exhausted: bool,
        }
        methods {
            ctor fn New();
            inst fn NextValue(alertDescription: u8) -> i64;
            inst fn _ctor() = ".ctor";
        }
    }
}
