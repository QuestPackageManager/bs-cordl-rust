use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InstanceProvider")]
cordl_type! {
    #[il2cpp("Zenject", "InstanceProvider", feature = "Zenject+InstanceProvider")]
    class InstanceProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _instance: __il::Gc<__il::Il2CppObject>,
            pub _instanceType: __il::Gc<crate::System::Type>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(instanceType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>, container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _GetAllInstancesWithInjectSplit_b__9_0() = "<GetAllInstancesWithInjectSplit>b__9_0";
            inst fn _ctor(instanceType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>, container: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
