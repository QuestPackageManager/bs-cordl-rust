use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InstantiateCallbackConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "InstantiateCallbackConditionCopyNonLazyBinder", feature = "Zenject+InstantiateCallbackConditionCopyNonLazyBinder")]
    class InstantiateCallbackConditionCopyNonLazyBinder: crate::Zenject::ConditionCopyNonLazyBinder {
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn OnInstantiated_Action_2_0(callback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "OnInstantiated";
            inst fn OnInstantiated_Action_2_1<T>(callback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, T>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "OnInstantiated";
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}
