use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+CopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "CopyNonLazyBinder", feature = "Zenject+CopyNonLazyBinder")]
    class CopyNonLazyBinder: crate::Zenject::NonLazyBinder {
        fields {
            pub _secondaryBindInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::BindInfo>>>,
        }
        methods {
            inst fn AddSecondaryCopyBindInfo(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn CopyIntoAllSubContainers() -> __il::Gc<crate::Zenject::NonLazyBinder>;
            inst fn CopyIntoDirectSubContainers() -> __il::Gc<crate::Zenject::NonLazyBinder>;
            inst fn MoveIntoAllSubContainers() -> __il::Gc<crate::Zenject::NonLazyBinder>;
            inst fn MoveIntoDirectSubContainers() -> __il::Gc<crate::Zenject::NonLazyBinder>;
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn SetInheritanceMethod(method: crate::Zenject::BindingInheritanceMethods);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}
