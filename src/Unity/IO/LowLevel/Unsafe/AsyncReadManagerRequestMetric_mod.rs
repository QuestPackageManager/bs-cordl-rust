use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+AsyncReadManagerRequestMetric")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "AsyncReadManagerRequestMetric", feature = "Unity+IO+LowLevel+Unsafe+AsyncReadManagerRequestMetric")]
    struct AsyncReadManagerRequestMetric {
        fields {
            pub _AssetName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _FileName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _OffsetBytes_k__BackingField: u64,
            pub _SizeBytes_k__BackingField: u64,
            pub _AssetTypeId_k__BackingField: u64,
            pub _CurrentBytesRead_k__BackingField: u64,
            pub _BatchReadCount_k__BackingField: u32,
            pub _IsBatchRead_k__BackingField: bool,
            pub _State_k__BackingField: crate::Unity::IO::LowLevel::Unsafe::ProcessingState,
            pub _ReadType_k__BackingField: crate::Unity::IO::LowLevel::Unsafe::FileReadType,
            pub _PriorityLevel_k__BackingField: crate::Unity::IO::LowLevel::Unsafe::Priority,
            pub _Subsystem_k__BackingField: crate::Unity::IO::LowLevel::Unsafe::AssetLoadingSubsystem,
            pub _RequestTimeMicroseconds_k__BackingField: f64,
            pub _TimeInQueueMicroseconds_k__BackingField: f64,
            pub _TotalTimeMicroseconds_k__BackingField: f64,
        }
    }
}
