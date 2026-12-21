use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactoryProvider_5")]
cordl_type! {
    #[il2cpp("Zenject", "IFactoryProvider`5", feature = "Zenject+IFactoryProvider_5")]
    class IFactoryProvider_5<TParam1, TParam2, TParam3, TParam4, TContract>: crate::Zenject::IFactoryProviderBase_1<TContract> {
        methods {
            virtual(8) fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, factoryId: crate::System::Guid);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, factoryId: crate::System::Guid) = ".ctor";
        }
    }
}
