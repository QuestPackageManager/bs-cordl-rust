use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchCullingOutputDrawCommands")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchCullingOutputDrawCommands", feature = "UnityEngine+Rendering+BatchCullingOutputDrawCommands")]
    struct BatchCullingOutputDrawCommands {
        fields {
            pub drawCommands: __il::Gc<__il::Il2CppObject>,
            pub indirectDrawCommands: __il::Gc<__il::Il2CppObject>,
            pub proceduralDrawCommands: __il::Gc<__il::Il2CppObject>,
            pub proceduralIndirectDrawCommands: __il::Gc<__il::Il2CppObject>,
            pub visibleInstances: __il::Gc<__il::Il2CppObject>,
            pub drawRanges: __il::Gc<__il::Il2CppObject>,
            pub instanceSortingPositions: __il::Gc<__il::Il2CppObject>,
            pub drawCommandPickingInstanceIDs: __il::Gc<__il::Il2CppObject>,
            pub drawCommandCount: i32,
            pub indirectDrawCommandCount: i32,
            pub proceduralDrawCommandCount: i32,
            pub proceduralIndirectDrawCommandCount: i32,
            pub visibleInstanceCount: i32,
            pub drawRangeCount: i32,
            pub instanceSortingPositionFloatCount: i32,
        }
    }
}
