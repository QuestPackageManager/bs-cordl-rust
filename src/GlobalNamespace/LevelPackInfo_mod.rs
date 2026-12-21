use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelPackInfo")]
cordl_type! {
    #[il2cpp("", "LevelPackInfo", feature = "LevelPackInfo")]
    class LevelPackInfo: __il::Il2CppObject {
        fields {
            pub _packID_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _levels_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LevelInfo>>>,
            pub _minimumProtocolVersion_k__BackingField: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_levels() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LevelInfo>>>;
            inst fn get_minimumProtocolVersion() -> u32;
            inst fn get_packID() -> __il::Gc<__il::Il2CppString>;
            inst fn set_levels(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LevelInfo>>>);
            inst fn set_minimumProtocolVersion(value: u32);
            inst fn set_packID(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
