use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsRecordLayer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsRecordLayer", feature = "Org+BouncyCastle+Crypto+Tls+DtlsRecordLayer")]
    class DtlsRecordLayer: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::DatagramTransport,
            crate::Org::BouncyCastle::Crypto::Tls::TlsCloseable,
        }
        fields {
            pub mTransport: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DatagramTransport>,
            pub mContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub mPeer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPeer>,
            pub mRecordQueue: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ByteQueue>,
            pub mClosed: bool,
            pub mFailed: bool,
            pub mReadVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>,
            pub mWriteVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>,
            pub mInHandshake: bool,
            pub mPlaintextLimit: i32,
            pub mCurrentEpoch: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsEpoch>,
            pub mPendingEpoch: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsEpoch>,
            pub mReadEpoch: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsEpoch>,
            pub mWriteEpoch: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsEpoch>,
            pub mRetransmit: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsHandshakeRetransmit>,
            pub mRetransmitEpoch: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsEpoch>,
            pub mRetransmitTimeout: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Timeout>,
        }
        consts {
            MAX_FRAGMENT_LENGTH: i32 = 16384i32;
            RECORD_HEADER_LENGTH: i32 = 13i32;
            RETRANSMIT_TIMEOUT: i64 = 240000i64;
            TCP_MSL: i64 = 120000i64;
        }
        methods {
            virtual(21) fn Close();
            inst fn CloseTransport();
            virtual(23) fn Fail(alertDescription: u8);
            virtual(22) fn Failed();
            static fn GetMacSequenceNumber(epoch: i32, sequence_number: i64) -> i64;
            virtual(17) fn GetReceiveLimit() -> i32;
            virtual(18) fn GetSendLimit() -> i32;
            virtual(15) fn HandshakeSuccessful(retransmit: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsHandshakeRetransmit>);
            virtual(14) fn InitPendingEpoch(pendingCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>);
            ctor fn New(transport: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DatagramTransport>, context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, peer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPeer>, contentType: u8);
            inst fn ProcessRecord(received: i32, record: __il::Gc<__il::Il2CppArray<u8>>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> i32;
            inst fn RaiseAlert(alertLevel: u8, alertDescription: u8, message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>);
            virtual(19) fn Receive(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, waitMillis: i32) -> i32;
            inst fn ReceiveDatagram(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, waitMillis: i32) -> i32;
            inst fn ReceiveRecord(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, waitMillis: i32) -> i32;
            virtual(16) fn ResetWriteEpoch();
            virtual(20) fn Send(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            static fn SendDatagram(sender: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DatagramTransport>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            inst fn SendRecord(contentType: u8, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(9) fn SetPlaintextLimit(plaintextLimit: i32);
            virtual(13) fn SetWriteVersion(writeVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            virtual(24) fn Warn(alertDescription: u8, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(transport: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DatagramTransport>, context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, peer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPeer>, contentType: u8) = ".ctor";
            inst fn get_IsClosed() -> bool;
            virtual(10) fn get_ReadEpoch() -> i32;
            virtual(11) fn get_ReadVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(12) fn set_ReadVersion(value: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
        }
    }
}
