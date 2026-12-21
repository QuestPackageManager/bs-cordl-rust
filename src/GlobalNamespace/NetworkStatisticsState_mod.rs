use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkStatisticsState")]
cordl_type! {
    #[il2cpp("", "NetworkStatisticsState", feature = "NetworkStatisticsState")]
    struct NetworkStatisticsState {
        fields {
            pub packetsSent: i64,
            pub packetsReceived: i64,
            pub bytesSent: i64,
            pub bytesReceived: i64,
            pub packetsLost: i64,
            pub packetsSentEncrypted: i64,
            pub packetsSentPlaintext: i64,
            pub packetsSentRejected: i64,
            pub packetsReceivedEncrypted: i64,
            pub packetsReceivedPlaintext: i64,
            pub packetsReceivedRejected: i64,
            pub encryptionProcessingTime: i64,
            pub decryptionProcessingTime: i64,
        }
        types {
            #[cfg(feature = "NetworkStatisticsState+NetworkStatisticsUpdateDelegate")]
            pub NetworkStatisticsUpdateDelegate = crate::GlobalNamespace::NetworkStatisticsState_NetworkStatisticsUpdateDelegate;
        }
        methods {
            inst fn _ctor(packetsSent: i64, packetsReceived: i64, bytesSent: i64, bytesReceived: i64, packetsLost: i64, packetsSentEncrypted: i64, packetsSentPlaintext: i64, packetsSentRejected: i64, packetsReceivedEncrypted: i64, packetsReceivedPlaintext: i64, packetsReceivedRejected: i64, encryptionProcessingTime: i64, decryptionProcessingTime: i64) = ".ctor";
            static fn op_Subtraction(a: __il::ByRef<crate::GlobalNamespace::NetworkStatisticsState>, b: __il::ByRef<crate::GlobalNamespace::NetworkStatisticsState>) -> crate::GlobalNamespace::NetworkStatisticsDelta;
        }
    }
}
#[cfg(feature = "cordl_class_NetworkStatisticsState+NetworkStatisticsUpdateDelegate")]
cordl_type! {
    #[il2cpp("", "NetworkStatisticsState/NetworkStatisticsUpdateDelegate", feature = "NetworkStatisticsState+NetworkStatisticsUpdateDelegate")]
    class NetworkStatisticsState_NetworkStatisticsUpdateDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(statisticsState: __il::ByRef<crate::GlobalNamespace::NetworkStatisticsState>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(statisticsState: __il::ByRef<crate::GlobalNamespace::NetworkStatisticsState>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(statisticsState: __il::ByRef<crate::GlobalNamespace::NetworkStatisticsState>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
