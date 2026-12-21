use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByMethod_2")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByMethod`2", feature = "Zenject+SubContainerCreatorByMethod_2")]
    class SubContainerCreatorByMethod_2<TParam1, TParam2>: crate::Zenject::SubContainerCreatorByMethodBase {
        fields {
            pub _installMethod: __il::Gc<crate::System::Action_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2>>,
        }
        methods {
            virtual(5) fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2>>) = ".ctor";
        }
    }
}
