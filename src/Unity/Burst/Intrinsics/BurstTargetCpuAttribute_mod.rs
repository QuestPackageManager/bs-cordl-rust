use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+BurstTargetCpuAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "BurstTargetCpuAttribute", feature = "Unity+Burst+Intrinsics+BurstTargetCpuAttribute")]
    class BurstTargetCpuAttribute: crate::System::Attribute {
        fields {
            pub TargetCpu: crate::Unity::Burst::BurstTargetCpu,
        }
        methods {
            ctor fn New(TargetCpu: crate::Unity::Burst::BurstTargetCpu);
            inst fn _ctor(TargetCpu: crate::Unity::Burst::BurstTargetCpu) = ".ctor";
        }
    }
}
