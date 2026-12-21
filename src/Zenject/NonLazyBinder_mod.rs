use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+NonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "NonLazyBinder", feature = "Zenject+NonLazyBinder")]
    class NonLazyBinder: crate::Zenject::IfNotBoundBinder {
        methods {
            inst fn Lazy() -> __il::Gc<crate::Zenject::IfNotBoundBinder>;
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn NonLazy() -> __il::Gc<crate::Zenject::IfNotBoundBinder>;
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}
