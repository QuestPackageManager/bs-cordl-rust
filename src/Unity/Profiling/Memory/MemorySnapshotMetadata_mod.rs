use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+Memory+MemorySnapshotMetadata")]
cordl_type! {
    #[il2cpp("Unity.Profiling.Memory", "MemorySnapshotMetadata", feature = "Unity+Profiling+Memory+MemorySnapshotMetadata")]
    class MemorySnapshotMetadata: __il::Il2CppObject {
        fields {
            pub _Description_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Data_k__BackingField: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Data() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Description() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Description(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
