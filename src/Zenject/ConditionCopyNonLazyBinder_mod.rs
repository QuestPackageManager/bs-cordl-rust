use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "ConditionCopyNonLazyBinder", feature = "Zenject+ConditionCopyNonLazyBinder")]
    class ConditionCopyNonLazyBinder: crate::Zenject::CopyNonLazyBinder {
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn When(condition: __il::Gc<crate::Zenject::BindingCondition>) -> __il::Gc<crate::Zenject::CopyNonLazyBinder>;
            inst fn WhenInjectedIntoInstance(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::CopyNonLazyBinder>;
            inst fn WhenInjectedInto_1<T>() -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "WhenInjectedInto";
            inst fn WhenInjectedInto_Il2CppArray0(targets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "WhenInjectedInto";
            inst fn WhenNotInjectedInto<T>() -> __il::Gc<crate::Zenject::CopyNonLazyBinder>;
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}
