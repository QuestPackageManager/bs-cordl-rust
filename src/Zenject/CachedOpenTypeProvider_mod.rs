use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+CachedOpenTypeProvider")]
cordl_type! {
    #[il2cpp("Zenject", "CachedOpenTypeProvider", feature = "Zenject+CachedOpenTypeProvider")]
    class CachedOpenTypeProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _creator: __il::Gc<crate::Zenject::IProvider>,
            pub _providerMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::CachedProvider>>>,
        }
        methods {
            inst fn ClearCache();
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(creator: __il::Gc<crate::Zenject::IProvider>);
            inst fn _ctor(creator: __il::Gc<crate::Zenject::IProvider>) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_NumInstances() -> i32;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
