use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "AsyncReadManagerMetricsFilters", feature = "Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
    class AsyncReadManagerMetricsFilters: __il::Il2CppObject {
        fields {
            pub TypeIDs: __il::Gc<__il::Il2CppArray<u64>>,
            pub States: __il::Gc<__il::Il2CppArray<crate::Unity::IO::LowLevel::Unsafe::ProcessingState>>,
            pub ReadTypes: __il::Gc<__il::Il2CppArray<crate::Unity::IO::LowLevel::Unsafe::FileReadType>>,
            pub PriorityLevels: __il::Gc<__il::Il2CppArray<crate::Unity::IO::LowLevel::Unsafe::Priority>>,
            pub Subsystems: __il::Gc<__il::Il2CppArray<crate::Unity::IO::LowLevel::Unsafe::AssetLoadingSubsystem>>,
        }
    }
}
