use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MipmapLimitDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine", "MipmapLimitDescriptor", feature = "UnityEngine+MipmapLimitDescriptor")]
    struct MipmapLimitDescriptor {
        fields {
            pub _useMipmapLimit_k__BackingField: bool,
            pub _groupName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(useMipmapLimit: bool, groupName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_groupName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_useMipmapLimit() -> bool;
        }
    }
}
