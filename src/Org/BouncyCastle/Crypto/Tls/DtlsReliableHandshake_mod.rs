use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsReliableHandshake", feature = "Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake")]
    class DtlsReliableHandshake: __il::Il2CppObject {
        fields {
            pub mRecordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>,
            pub mHandshakeTimeout: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Timeout>,
            pub mHandshakeHash: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>,
            pub mCurrentInboundFlight: __il::Gc<crate::System::Collections::IDictionary>,
            pub mPreviousInboundFlight: __il::Gc<crate::System::Collections::IDictionary>,
            pub mOutboundFlight: __il::Gc<crate::System::Collections::IList>,
            pub mResendMillis: i32,
            pub mResendTimeout: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Timeout>,
            pub mMessageSeq: i32,
            pub mNextReceiveSeq: i32,
        }
        consts {
            InitialResendMillis: i32 = 1000i32;
            MaxReceiveAhead: i32 = 16i32;
            MaxResendMillis: i32 = 60000i32;
            MessageHeaderLength: i32 = 12i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+Message")]
            pub Message = crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_Message;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+RecordLayerBuffer")]
            pub RecordLayerBuffer = crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_RecordLayerBuffer;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+Retransmit")]
            pub Retransmit = crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_Retransmit;
        }
        methods {
            inst fn BackOff(timeoutMillis: i32) -> i32;
            static fn CheckAll(inboundFlight: __il::Gc<crate::System::Collections::IDictionary>) -> bool;
            inst fn CheckInboundFlight();
            inst fn Finish();
            inst fn GetPendingMessage() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_Message>;
            ctor fn New(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, transport: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>, timeoutMillis: i32);
            inst fn NotifyHelloComplete();
            inst fn PrepareInboundFlight(nextFlight: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn PrepareToFinish() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>;
            inst fn ProcessRecord(windowSize: i32, epoch: i32, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            inst fn ReceiveMessage() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_Message>;
            inst fn ReceiveMessageBody(msg_type: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ResendOutboundFlight();
            static fn ResetAll(inboundFlight: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn ResetHandshakeMessagesDigest();
            inst fn SendMessage(msg_type: u8, body: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn UpdateHandshakeMessagesDigest(message: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_Message>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_Message>;
            inst fn WriteHandshakeFragment(message: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_Message>, fragment_offset: i32, fragment_length: i32);
            inst fn WriteMessage(message: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake_Message>);
            inst fn _ctor(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, transport: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>, timeoutMillis: i32) = ".ctor";
            inst fn get_HandshakeHash() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+Message")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsReliableHandshake/Message", feature = "Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+Message")]
    class DtlsReliableHandshake_Message: __il::Il2CppObject {
        fields {
            pub mMessageSeq: i32,
            pub mMsgType: u8,
            pub mBody: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(message_seq: i32, msg_type: u8, body: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(message_seq: i32, msg_type: u8, body: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Body() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Seq() -> i32;
            inst fn get_Type() -> u8;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+RecordLayerBuffer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsReliableHandshake/RecordLayerBuffer", feature = "Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+RecordLayerBuffer")]
    class DtlsReliableHandshake_RecordLayerBuffer: crate::System::IO::MemoryStream {
        methods {
            ctor fn New(_cordl_size: i32);
            inst fn SendToRecordLayer(recordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>);
            inst fn _ctor(_cordl_size: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+Retransmit")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsReliableHandshake/Retransmit", feature = "Org+BouncyCastle+Crypto+Tls+DtlsReliableHandshake+Retransmit")]
    class DtlsReliableHandshake_Retransmit: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::DtlsHandshakeRetransmit,
        }
        fields {
            pub mOuter: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake>,
        }
        methods {
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake>);
            inst fn ReceivedHandshakeRecord(epoch: i32, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReliableHandshake>) = ".ctor";
        }
    }
}
