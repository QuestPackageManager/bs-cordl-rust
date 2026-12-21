use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IfNotBoundBinder")]
cordl_type! {
    #[il2cpp("Zenject", "IfNotBoundBinder", feature = "Zenject+IfNotBoundBinder")]
    class IfNotBoundBinder: __il::Il2CppObject {
        fields {
            pub _BindInfo_k__BackingField: __il::Gc<crate::Zenject::BindInfo>,
        }
        methods {
            inst fn IfNotBound();
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
            inst fn get_BindInfo() -> __il::Gc<crate::Zenject::BindInfo>;
            inst fn set_BindInfo(value: __il::Gc<crate::Zenject::BindInfo>);
        }
    }
}
