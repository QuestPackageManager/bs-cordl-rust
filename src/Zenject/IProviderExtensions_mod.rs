use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IProviderExtensions")]
cordl_type! {
    #[il2cpp("Zenject", "IProviderExtensions", feature = "Zenject+IProviderExtensions")]
    class IProviderExtensions: __il::Il2CppObject {
        methods {
            static fn GetAllInstancesWithInjectSplit(creator: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            static fn GetAllInstances_IProvider_InjectContext_List_1_0(creator: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>) = "GetAllInstances";
            static fn GetAllInstances_List_1_1(creator: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>) = "GetAllInstances";
            static fn GetInstance_IProvider_InjectContext0(creator: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<__il::Il2CppObject> = "GetInstance";
            static fn GetInstance_List_1_1(creator: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<__il::Il2CppObject> = "GetInstance";
            static fn NoDomainReloadInit();
            static fn TryGetInstance_IProvider_InjectContext0(creator: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<__il::Il2CppObject> = "TryGetInstance";
            static fn TryGetInstance_List_1_1(creator: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<__il::Il2CppObject> = "TryGetInstance";
        }
    }
}
