use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IProvider")]
cordl_type! {
    #[il2cpp("Zenject", "IProvider", feature = "Zenject+IProvider")]
    interface IProvider, contract = IProvider_Methods {
        methods {
            virtual(3) fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, instances: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            virtual(2) fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            virtual(1) fn get_IsCached() -> bool;
            virtual(0) fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
