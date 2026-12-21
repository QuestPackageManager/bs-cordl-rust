use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRColocationSession")]
cordl_type! {
    #[il2cpp("", "OVRColocationSession", feature = "OVRColocationSession")]
    class OVRColocationSession: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRColocationSession+Data")]
            pub Data = crate::GlobalNamespace::OVRColocationSession_Data;
            #[cfg(feature = "OVRColocationSession+Result")]
            pub Result = crate::GlobalNamespace::OVRColocationSession_Result;
        }
        methods {
            ctor fn New();
            static fn OnColocationSessionAdvertisementComplete(requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result);
            static fn OnColocationSessionDiscoveryComplete(requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result);
            static fn OnColocationSessionDiscoveryResult(requestId: u64, uuid: crate::System::Guid, metaDataCount: u32, metaDataPtr: __il::Gc<__il::Il2CppObject>);
            static fn OnColocationSessionStartAdvertisementComplete(requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result, uuid: crate::System::Guid);
            static fn OnColocationSessionStartDiscoveryComplete(requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result);
            static fn OnColocationSessionStopAdvertisementComplete(requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result);
            static fn OnColocationSessionStopDiscoveryComplete(requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result);
            static fn StartAdvertisementAsync(colocationSessionData: crate::System::ReadOnlySpan_1<u8>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<crate::System::Guid, crate::GlobalNamespace::OVRColocationSession_Result>>;
            static fn StartDiscoveryAsync() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRColocationSession_Result>>;
            static fn StopAdvertisementAsync() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRColocationSession_Result>>;
            static fn StopDiscoveryAsync() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRColocationSession_Result>>;
            inst fn _ctor() = ".ctor";
            static fn add_ColocationSessionDiscovered(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRColocationSession_Data>>);
            static fn remove_ColocationSessionDiscovered(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRColocationSession_Data>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRColocationSession+Data")]
cordl_type! {
    #[il2cpp("", "OVRColocationSession/Data", feature = "OVRColocationSession+Data")]
    struct OVRColocationSession_Data {
        fields {
            pub _AdvertisementUuid_k__BackingField: crate::System::Guid,
            pub _Metadata_k__BackingField: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            MaxMetadataSize: i32 = 1024i32;
        }
        methods {
            inst fn get_AdvertisementUuid() -> crate::System::Guid;
            inst fn get_Metadata() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn set_AdvertisementUuid(value: crate::System::Guid);
            inst fn set_Metadata(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRColocationSession+Result")]
cordl_type! {
    #[il2cpp("", "OVRColocationSession/Result")]
    enum OVRColocationSession_Result: i32 {
        AlreadyAdvertising = 3001i32,
        AlreadyDiscovering = 3002i32,
        Failure = -1000i32,
        InvalidData = -1008i32,
        NetworkFailed = -3002i32,
        NoDiscoveryMethodAvailable = -3003i32,
        OperationFailed = -1006i32,
        Success = 0i32,
        Unsupported = -1004i32,
    }
}
