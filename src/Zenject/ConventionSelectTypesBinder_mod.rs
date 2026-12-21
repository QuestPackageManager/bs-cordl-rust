use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConventionSelectTypesBinder")]
cordl_type! {
    #[il2cpp("Zenject", "ConventionSelectTypesBinder", feature = "Zenject+ConventionSelectTypesBinder")]
    class ConventionSelectTypesBinder: __il::Il2CppObject {
        fields {
            pub _bindInfo: __il::Gc<crate::Zenject::ConventionBindInfo>,
        }
        methods {
            inst fn AllAbstractClasses() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn AllClasses() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn AllInterfaces() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn AllNonAbstractClasses() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn AllTypes() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn CreateNextBinder() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::ConventionBindInfo>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::ConventionBindInfo>) = ".ctor";
        }
    }
}
