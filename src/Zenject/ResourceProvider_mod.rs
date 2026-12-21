use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ResourceProvider")]
cordl_type! {
    #[il2cpp("Zenject", "ResourceProvider", feature = "Zenject+ResourceProvider")]
    class ResourceProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _resourceType: __il::Gc<crate::System::Type>,
            pub _resourcePath: __il::Gc<__il::Il2CppString>,
            pub _matchSingle: bool,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(resourcePath: __il::Gc<__il::Il2CppString>, resourceType: __il::Gc<crate::System::Type>, matchSingle: bool);
            inst fn _ctor(resourcePath: __il::Gc<__il::Il2CppString>, resourceType: __il::Gc<crate::System::Type>, matchSingle: bool) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
