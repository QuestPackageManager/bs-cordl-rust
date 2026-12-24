use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+BuildingBlock")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "BuildingBlock", feature = "Meta+XR+BuildingBlocks+BuildingBlock")]
    class BuildingBlock: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub blockId: __il::Gc<__il::Il2CppString>,
            pub instanceId: __il::Gc<__il::Il2CppString>,
            pub version: i32,
            pub installationRoutineCheckpoint: __il::Gc<crate::Meta::XR::BuildingBlocks::InstallationRoutineCheckpoint>,
        }
        methods {
            inst fn Awake();
            inst fn HasDuplicateInstanceId() -> bool;
            ctor fn New();
            inst fn ResetInstanceId();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_BlockId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InstallationRoutineCheckpoint() -> __il::Gc<crate::Meta::XR::BuildingBlocks::InstallationRoutineCheckpoint>;
            inst fn get_InstanceId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> i32;
            inst fn set_InstallationRoutineCheckpoint(value: __il::Gc<crate::Meta::XR::BuildingBlocks::InstallationRoutineCheckpoint>);
        }
    }
}
