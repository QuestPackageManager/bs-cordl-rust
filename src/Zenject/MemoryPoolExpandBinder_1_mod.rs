use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPoolExpandBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPoolExpandBinder`1", feature = "Zenject+MemoryPoolExpandBinder_1")]
    class MemoryPoolExpandBinder_1<TContract>: crate::Zenject::FactoryArgumentsToChoiceBinder_1<TContract> {
        fields {
            pub _MemoryPoolBindInfo_k__BackingField: __il::Gc<crate::Zenject::MemoryPoolBindInfo>,
        }
        methods {
            inst fn ExpandByDoubling(showExpandWarning: bool) -> __il::Gc<crate::Zenject::FactoryArgumentsToChoiceBinder_1<TContract>>;
            inst fn ExpandByOneAtATime(showExpandWarning: bool) -> __il::Gc<crate::Zenject::FactoryArgumentsToChoiceBinder_1<TContract>>;
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>) = ".ctor";
            inst fn get_MemoryPoolBindInfo() -> __il::Gc<crate::Zenject::MemoryPoolBindInfo>;
            inst fn set_MemoryPoolBindInfo(value: __il::Gc<crate::Zenject::MemoryPoolBindInfo>);
        }
    }
}
