use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPoolBindInfo")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPoolBindInfo", feature = "Zenject+MemoryPoolBindInfo")]
    class MemoryPoolBindInfo: __il::Il2CppObject {
        fields {
            pub _ShowExpandWarning_k__BackingField: bool,
            pub _ExpandMethod_k__BackingField: crate::Zenject::PoolExpandMethods,
            pub _InitialSize_k__BackingField: i32,
            pub _MaxSize_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ExpandMethod() -> crate::Zenject::PoolExpandMethods;
            inst fn get_InitialSize() -> i32;
            inst fn get_MaxSize() -> i32;
            inst fn get_ShowExpandWarning() -> bool;
            inst fn set_ExpandMethod(value: crate::Zenject::PoolExpandMethods);
            inst fn set_InitialSize(value: i32);
            inst fn set_MaxSize(value: i32);
            inst fn set_ShowExpandWarning(value: bool);
        }
    }
}
