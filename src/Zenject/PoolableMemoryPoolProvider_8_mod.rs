use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableMemoryPoolProvider_8")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableMemoryPoolProvider`8", feature = "Zenject+PoolableMemoryPoolProvider_8")]
    class PoolableMemoryPoolProvider_8<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract, TMemoryPool>: crate::Zenject::PoolableMemoryPoolProviderBase_1<TContract> {
        implements {
            crate::Zenject::IValidatable,
        }
        fields {
            pub _pool: TMemoryPool,
        }
        methods {
            virtual(8) fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, poolId: crate::System::Guid);
            inst fn Validate();
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, poolId: crate::System::Guid) = ".ctor";
        }
    }
}
