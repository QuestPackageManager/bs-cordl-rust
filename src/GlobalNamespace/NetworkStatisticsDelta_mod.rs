use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkStatisticsDelta")]
cordl_type! {
    #[il2cpp("", "NetworkStatisticsDelta", feature = "NetworkStatisticsDelta")]
    struct NetworkStatisticsDelta {
        fields {
            pub packetsSentDelta: i64,
            pub packetsReceivedDelta: i64,
            pub bytesSentDelta: i64,
            pub bytesReceivedDelta: i64,
            pub packetsLostDelta: i64,
            pub packetsSentEncryptedDelta: i64,
            pub packetsSentPlaintextDelta: i64,
            pub packetsSentRejectedDelta: i64,
            pub packetsReceivedEncryptedDelta: i64,
            pub packetsReceivedPlaintextDelta: i64,
            pub packetsReceivedRejectedDelta: i64,
            pub encryptionProcessingTimeDelta: i64,
            pub decryptionProcessingTimeDelta: i64,
        }
        methods {
            inst fn _ctor(packetsSentDelta: i64, packetsReceivedDelta: i64, bytesSentDelta: i64, bytesReceivedDelta: i64, packetsLostDelta: i64, packetsSentEncryptedDelta: i64, packetsSentPlaintextDelta: i64, packetsSentRejectedDelta: i64, packetsReceivedEncryptedDelta: i64, packetsReceivedPlaintextDelta: i64, packetsReceivedRejectedDelta: i64, encryptionProcessingTimeDelta: i64, decryptionProcessingTimeDelta: i64) = ".ctor";
        }
    }
}
