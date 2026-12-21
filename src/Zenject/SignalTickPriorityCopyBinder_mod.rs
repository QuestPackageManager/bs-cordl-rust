use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalTickPriorityCopyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "SignalTickPriorityCopyBinder", feature = "Zenject+SignalTickPriorityCopyBinder")]
    class SignalTickPriorityCopyBinder: crate::Zenject::SignalCopyBinder {
        fields {
            pub _SignalBindInfo_k__BackingField: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>,
        }
        methods {
            ctor fn New(signalBindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>);
            inst fn WithTickPriority(priority: i32) -> __il::Gc<crate::Zenject::SignalCopyBinder>;
            inst fn _ctor(signalBindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>) = ".ctor";
            inst fn get_SignalBindInfo() -> __il::Gc<crate::Zenject::SignalDeclarationBindInfo>;
            inst fn set_SignalBindInfo(value: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>);
        }
    }
}
