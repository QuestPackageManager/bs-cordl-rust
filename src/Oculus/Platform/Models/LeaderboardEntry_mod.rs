use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LeaderboardEntry")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LeaderboardEntry", feature = "Oculus+Platform+Models+LeaderboardEntry")]
    class LeaderboardEntry: __il::Il2CppObject {
        fields {
            pub DisplayScore: __il::Gc<__il::Il2CppString>,
            pub ExtraData: __il::Gc<__il::Il2CppArray<u8>>,
            pub _cordl_ID: u64,
            pub Rank: i32,
            pub Score: i64,
            pub SupplementaryMetricOptional: __il::Gc<crate::Oculus::Platform::Models::SupplementaryMetric>,
            pub SupplementaryMetric: __il::Gc<crate::Oculus::Platform::Models::SupplementaryMetric>,
            pub Timestamp: crate::System::DateTime,
            pub User: __il::Gc<crate::Oculus::Platform::Models::User>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
